//! The network edge of the collector. Adapters ask for pages through `Fetch`,
//! so tests replay recorded responses and never open a connection to the
//! internet. Every request has a timeout and every body a size limit.

use std::cell::Cell;
use std::thread;
use std::time::Duration;

/// Sent with every request so the sources can tell who is asking.
pub const USER_AGENT: &str =
    "model-threat-intel-collector/0.1 (+https://github.com/senbonai/model-threat-intel)";

/// The default bound on one response body: 16 MiB.
pub const BODY_LIMIT: u64 = 16 * 1024 * 1024;

/// A response: its HTTP status, its body as text and its `Link` header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
    pub link: Option<String>,
}

/// Headers to send, as (name, value) pairs.
pub type Headers<'a> = &'a [(&'a str, String)];

/// Where the collector reads from. The real one is `Http`.
pub trait Fetch {
    fn get(&self, url: &str, headers: Headers) -> Result<Reply, String>;
    /// A HEAD request: the status and headers only, with no body downloaded.
    fn head(&self, url: &str, headers: Headers) -> Result<Reply, String>;
    fn post_json(&self, url: &str, body: &str, headers: Headers) -> Result<Reply, String>;
}

/// Turns a reply into its body, or a plain reason when the status is not 2xx.
pub fn expect_ok(url: &str, reply: Reply) -> Result<String, String> {
    ok_reply(url, reply).map(|reply| reply.body)
}

/// The reply itself when its status is 2xx, or a plain reason.
pub fn ok_reply(url: &str, reply: Reply) -> Result<Reply, String> {
    if (200..300).contains(&reply.status) {
        Ok(reply)
    } else {
        Err(format!("HTTP {} from {url}", reply.status))
    }
}

/// The real client, with a connect timeout, an overall timeout and a body limit.
pub struct Http {
    agent: ureq::Agent,
    limit: u64,
}

impl Default for Http {
    fn default() -> Self {
        Http::new()
    }
}

impl Http {
    /// The client the collector uses in production.
    pub fn new() -> Http {
        Http::with_limits(Duration::from_secs(10), Duration::from_secs(30), BODY_LIMIT)
    }

    /// A client with explicit limits (tests use short ones).
    pub fn with_limits(connect: Duration, overall: Duration, limit: u64) -> Http {
        let config = ureq::Agent::config_builder()
            .timeout_connect(Some(connect))
            .timeout_global(Some(overall))
            .http_status_as_error(false)
            .user_agent(USER_AGENT)
            .build();
        Http {
            agent: ureq::Agent::new_with_config(config),
            limit,
        }
    }

    fn finish(
        &self,
        url: &str,
        result: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    ) -> Result<Reply, String> {
        let mut response = result.map_err(|e| format!("could not reach {url}: {e}"))?;
        let status = response.status().as_u16();
        let link = response
            .headers()
            .get("link")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let body = response
            .body_mut()
            .with_config()
            .limit(self.limit)
            .read_to_string()
            .map_err(|e| format!("could not read the body from {url}: {e}"))?;
        Ok(Reply { status, body, link })
    }
}

impl Fetch for Http {
    fn get(&self, url: &str, headers: Headers) -> Result<Reply, String> {
        let mut request = self.agent.get(url);
        for (name, value) in headers {
            request = request.header(*name, value.as_str());
        }
        self.finish(url, request.call())
    }

    // Redirects are followed, and the client never sends an Authorization header
    // to the host a redirect points at, so a token stays with the Hub.
    fn head(&self, url: &str, headers: Headers) -> Result<Reply, String> {
        let mut request = self.agent.head(url);
        for (name, value) in headers {
            request = request.header(*name, value.as_str());
        }
        self.finish(url, request.call())
    }

    fn post_json(&self, url: &str, body: &str, headers: Headers) -> Result<Reply, String> {
        let mut request = self
            .agent
            .post(url)
            .header("Content-Type", "application/json");
        for (name, value) in headers {
            request = request.header(*name, value.as_str());
        }
        self.finish(url, request.send(body))
    }
}

/// The waits before the second and third tries of a request.
pub const RETRY_WAITS: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(10)];

/// The most repeated tries one run may make, so a source that is down cannot use up the job.
pub const RETRY_BUDGET: usize = 20;

/// A fetcher that tries again, after a wait, when a request does not arrive or the server answers
/// 429 or 5xx.
pub struct Retrying<F> {
    inner: F,
    waits: Vec<Duration>,
    left: Cell<usize>,
}

impl<F: Fetch> Retrying<F> {
    pub fn new(inner: F, waits: &[Duration], budget: usize) -> Retrying<F> {
        Retrying {
            inner,
            waits: waits.to_vec(),
            left: Cell::new(budget),
        }
    }

    fn attempt(&self, request: impl Fn(&F) -> Result<Reply, String>) -> Result<Reply, String> {
        let mut answer = request(&self.inner);
        for wait in &self.waits {
            let passing = match &answer {
                Ok(reply) => reply.status == 429 || reply.status >= 500,
                Err(_) => true,
            };
            if !passing || self.left.get() == 0 {
                break;
            }
            self.left.set(self.left.get() - 1);
            thread::sleep(*wait);
            answer = request(&self.inner);
        }
        answer
    }
}

impl<F: Fetch> Fetch for Retrying<F> {
    fn get(&self, url: &str, headers: Headers) -> Result<Reply, String> {
        self.attempt(|inner| inner.get(url, headers))
    }
    fn head(&self, url: &str, headers: Headers) -> Result<Reply, String> {
        self.attempt(|inner| inner.head(url, headers))
    }
    fn post_json(&self, url: &str, body: &str, headers: Headers) -> Result<Reply, String> {
        self.attempt(|inner| inner.post_json(url, body, headers))
    }
}

/// A fetcher that answers from recorded routes, for tests.
#[cfg(test)]
pub(crate) mod canned {
    use super::*;
    use std::cell::RefCell;

    /// Routes are matched by prefix, first match wins. A URL with no route is an error.
    pub struct Canned {
        routes: Vec<(String, Result<Reply, String>)>,
        pub requests: RefCell<Vec<(String, Vec<String>)>>,
    }

    impl Canned {
        pub fn new(routes: Vec<(&str, u16, &str)>) -> Canned {
            Canned {
                routes: routes
                    .into_iter()
                    .map(|(prefix, status, body)| {
                        (
                            prefix.to_string(),
                            Ok(Reply {
                                status,
                                body: body.to_string(),
                                link: None,
                            }),
                        )
                    })
                    .collect(),
                requests: RefCell::new(Vec::new()),
            }
        }

        /// A 200 route with a `Link` header, ahead of the routes already there.
        pub fn with_page(mut self, prefix: &str, body: &str, link: Option<&str>) -> Canned {
            let reply = Reply {
                status: 200,
                body: body.to_string(),
                link: link.map(str::to_string),
            };
            self.routes.insert(0, (prefix.to_string(), Ok(reply)));
            self
        }

        /// A route that fails at the transport level.
        pub fn failing(prefix: &str, reason: &str) -> (String, Result<Reply, String>) {
            (prefix.to_string(), Err(reason.to_string()))
        }

        pub fn with_error(mut self, route: (String, Result<Reply, String>)) -> Canned {
            self.routes.insert(0, route);
            self
        }

        fn answer(&self, url: &str, headers: Headers) -> Result<Reply, String> {
            self.requests.borrow_mut().push((
                url.to_string(),
                headers.iter().map(|(n, _)| n.to_string()).collect(),
            ));
            match self
                .routes
                .iter()
                .find(|(prefix, _)| url.starts_with(prefix))
            {
                Some((_, answer)) => answer.clone(),
                None => Err(format!("no recorded response for {url}")),
            }
        }
    }

    impl Fetch for Canned {
        fn get(&self, url: &str, headers: Headers) -> Result<Reply, String> {
            self.answer(url, headers)
        }
        fn head(&self, url: &str, headers: Headers) -> Result<Reply, String> {
            self.answer(url, headers)
        }
        fn post_json(&self, url: &str, _body: &str, headers: Headers) -> Result<Reply, String> {
            self.answer(url, headers)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// Serves one request on a loopback port, then answers with `response`.
    fn serve_once(response: &'static str, delay: Duration) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                thread::sleep(delay);
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{addr}/page")
    }

    fn quick(limit: u64) -> Http {
        Http::with_limits(Duration::from_secs(2), Duration::from_secs(3), limit)
    }

    const OK: &str = "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";

    #[test]
    fn reads_a_loopback_page() {
        let url = serve_once(OK, Duration::ZERO);
        let reply = quick(BODY_LIMIT).get(&url, &[]).unwrap();
        assert_eq!(reply.status, 200);
        assert_eq!(reply.body, "hello");
        assert_eq!(expect_ok(&url, reply).unwrap(), "hello");
    }

    #[test]
    fn the_link_header_is_kept() {
        let linked = "HTTP/1.1 200 OK\r\nLink: <https://a.example/?after=x>; rel=\"next\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let url = serve_once(linked, Duration::ZERO);
        let reply = quick(BODY_LIMIT).get(&url, &[]).unwrap();
        assert_eq!(
            reply.link.as_deref(),
            Some("<https://a.example/?after=x>; rel=\"next\"")
        );
    }

    #[test]
    fn a_non_2xx_status_is_reported_with_its_url() {
        let not_found = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let url = serve_once(not_found, Duration::ZERO);
        let reply = quick(BODY_LIMIT).get(&url, &[]).unwrap();
        assert_eq!(reply.status, 404);
        let err = expect_ok(&url, reply).unwrap_err();
        assert!(err.contains("HTTP 404") && err.contains(&url));
    }

    #[test]
    fn a_body_over_the_limit_is_an_error() {
        let url = serve_once(OK, Duration::ZERO);
        let err = quick(2).get(&url, &[]).unwrap_err();
        assert!(err.contains("could not read the body"), "{err}");
    }

    #[test]
    fn a_silent_server_hits_the_timeout() {
        let url = serve_once(OK, Duration::from_secs(6));
        let client = Http::with_limits(
            Duration::from_secs(2),
            Duration::from_millis(400),
            BODY_LIMIT,
        );
        let err = client.get(&url, &[]).unwrap_err();
        assert!(err.contains("could not reach"), "{err}");
    }

    #[test]
    fn a_refused_connection_names_the_url() {
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let url = format!("http://127.0.0.1:{port}/gone");
        let err = quick(BODY_LIMIT).get(&url, &[]).unwrap_err();
        assert!(err.contains(&url), "{err}");
    }

    #[test]
    fn a_head_request_reports_the_status_without_a_body() {
        let url = serve_once(OK, Duration::ZERO);
        let reply = quick(BODY_LIMIT)
            .head(&url, &[("Authorization", "Bearer x".to_string())])
            .unwrap();
        assert_eq!(reply.status, 200);
    }

    #[test]
    fn posts_a_json_body() {
        let url = serve_once(OK, Duration::ZERO);
        let reply = quick(BODY_LIMIT)
            .post_json(&url, "{\"a\":1}", &[("X-Test", "1".to_string())])
            .unwrap();
        assert_eq!(reply.body, "hello");
    }

    #[test]
    fn the_production_client_builds() {
        let _ = Http::new();
    }

    #[test]
    fn canned_routes_match_by_prefix_and_record_headers() {
        let canned = canned::Canned::new(vec![("https://a.example/", 200, "one")]);
        let headers = [("Authorization", "Bearer x".to_string())];
        assert_eq!(
            canned.get("https://a.example/x", &headers).unwrap().body,
            "one"
        );
        assert!(canned
            .get("https://b.example/", &[])
            .unwrap_err()
            .contains("no recorded"));
        assert_eq!(
            canned.requests.borrow()[0].1,
            vec!["Authorization".to_string()]
        );
        let failing = canned::Canned::new(vec![])
            .with_error(canned::Canned::failing("https://c.example/", "timed out"));
        assert_eq!(
            failing.get("https://c.example/", &[]).unwrap_err(),
            "timed out"
        );
        let body = canned::Canned::new(vec![("https://d.example/", 200, "posted")]);
        assert_eq!(
            body.post_json("https://d.example/q", "{}", &[])
                .unwrap()
                .body,
            "posted"
        );
    }

    /// Answers from a list, one answer for each request.
    struct Script(RefCell<Vec<Result<Reply, String>>>);

    impl Script {
        fn next(&self) -> Result<Reply, String> {
            self.0.borrow_mut().remove(0)
        }
    }

    impl Fetch for Script {
        fn get(&self, _: &str, _: Headers) -> Result<Reply, String> {
            self.next()
        }
        fn head(&self, _: &str, _: Headers) -> Result<Reply, String> {
            self.next()
        }
        fn post_json(&self, _: &str, _: &str, _: Headers) -> Result<Reply, String> {
            self.next()
        }
    }

    fn status(code: u16) -> Result<Reply, String> {
        Ok(Reply {
            status: code,
            body: String::new(),
            link: None,
        })
    }

    fn retrying(answers: Vec<Result<Reply, String>>, budget: usize) -> Retrying<Script> {
        let waits = [Duration::ZERO, Duration::ZERO];
        Retrying::new(Script(RefCell::new(answers)), &waits, budget)
    }

    #[test]
    fn a_lost_request_and_a_busy_server_are_tried_again() {
        let fetch = retrying(vec![Err("reset".into()), status(503), status(200)], 9);
        assert_eq!(fetch.get("u", &[]).unwrap().status, 200);
        let fetch = retrying(vec![status(429), status(200)], 9);
        assert_eq!(fetch.head("u", &[]).unwrap().status, 200);
        let fetch = retrying(vec![status(500), status(200)], 9);
        assert_eq!(fetch.post_json("u", "{}", &[]).unwrap().status, 200);
    }

    #[test]
    fn a_settled_answer_is_not_asked_for_again() {
        let fetch = retrying(vec![status(404)], 9);
        assert_eq!(fetch.get("u", &[]).unwrap().status, 404);
    }

    #[test]
    fn the_third_failure_is_the_answer() {
        let fetch = retrying(vec![Err("a".into()), Err("b".into()), Err("c".into())], 9);
        assert_eq!(fetch.get("u", &[]).unwrap_err(), "c");
    }

    #[test]
    fn a_run_stops_retrying_when_its_budget_is_spent() {
        let fetch = retrying(vec![Err("a".into()), Err("b".into()), Err("c".into())], 1);
        assert_eq!(fetch.get("u", &[]).unwrap_err(), "b");
        assert_eq!(fetch.get("u", &[]).unwrap_err(), "c");
    }
}
