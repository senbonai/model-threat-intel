//! The adapter contract. Every collector source is one `Source`: it
//! names its requests (units), fetches each one, splits the answer into raw
//! items, checks each item against its contract, and normalises it into a
//! candidate or a lead. A source whose format drifts is quarantined:
//! it contributes nothing to the run, its drift is named in the tickets, and
//! the other sources carry on. A quarantined source never guesses a field.

use super::candidate::Candidate;
use super::fetch::{ok_reply, Fetch, Reply};
use super::SourceRun;
use crate::date::Date;

/// Above this share of items that fail the contract, a source is quarantined.
pub const DRIFT_PERCENT: usize = 5;

/// What an adapter expects its source to look like on every answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Contract {
    /// The shape in plain words, quoted in the quarantine reason.
    pub shape: &'static str,
}

/// An answer or item that does not match the contract: the first failing
/// field, named where the parser can name it, and the reason in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    pub field: String,
    pub reason: String,
}

impl Drift {
    /// A drift from a parser error. A missing field is named; any other error
    /// is reported without a field name rather than guessing one.
    pub fn new(error: &serde_json::Error, reason: String) -> Drift {
        Drift {
            field: field_of(error),
            reason,
        }
    }

    /// A drift in one item, with the parser's own words.
    pub fn item(error: &serde_json::Error) -> Drift {
        Drift::new(
            error,
            format!("an item is not in the expected form: {error}"),
        )
    }
}

/// The name a parser error gives for a missing field, or the error's own text
/// up to its position when the error names no field.
fn field_of(error: &serde_json::Error) -> String {
    let text = error.to_string();
    if let Some(name) = text
        .strip_prefix("missing field `")
        .and_then(|rest| rest.split('`').next())
    {
        return name.to_string();
    }
    text.split(" at line ")
        .next()
        .unwrap_or_default()
        .to_string()
}

/// A source taken out of a run because its format drifted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quarantine {
    pub source: String,
    pub field: String,
    pub reason: String,
}

/// One request the source makes in a run: a scope, a package, a project or a feed.
#[derive(Debug, Clone)]
pub struct Unit<K> {
    pub key: K,
    /// The words a log line starts with, such as "repository ggml-org/llama.cpp".
    pub label: String,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    /// The JSON body of a POST, or `None` for a GET.
    pub post: Option<String>,
}

/// What normalising one item gives: a candidate for the archive, or a lead a
/// person should read (no category or no contract for a record yet).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Candidate(Box<Candidate>),
    Lead(String),
    /// The source withdrew an advisory that an existing record may hold.
    Withdrawal(Withdrawal),
}

/// A withdrawn advisory. The collector mirrors it into the Corrections of any
/// existing record that names it; the record is kept, never deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Withdrawal {
    pub advisory_id: String,
    pub withdrawn_on: Date,
    /// The publisher, as the correction names it.
    pub publisher: &'static str,
}

/// The words that make a package, advisory or post about an agent, a skill or a
/// model. One list for every source that reads package names or summaries, so
/// the rule is the same everywhere.
pub const AGENT_GATE: [&str; 6] = ["skill", "mcp", "agent", "model", "gguf", "pickle"];

/// Whether a text contains one of the `AGENT_GATE` words, ignoring case.
pub fn passes_agent_gate(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    AGENT_GATE.iter().any(|word| lower.contains(word))
}

impl Outcome {
    /// A candidate outcome. Boxed, so the lead variant does not pay for its size.
    pub fn candidate(candidate: Candidate) -> Outcome {
        Outcome::Candidate(Box::new(candidate))
    }
}

/// One collector source. Each method does one job, so a failure names its stage.
pub trait Source {
    /// The raw item as the source sent it, kept with its unit's key.
    type Raw;
    /// The item after the contract check, ready to normalise.
    type Typed;
    /// What one unit is: a scope, a package, a project or the feed.
    type Key: Clone;

    /// A stable id, used in tickets and logs.
    fn id(&self) -> &'static str;
    /// The name a run summary prints.
    fn name(&self) -> &'static str;
    fn contract(&self) -> &Contract;
    /// Every request of one run, in order.
    fn units(&self) -> Vec<Unit<Self::Key>>;
    /// Fetches one unit. A transport or status failure is a plain reason; it is
    /// not a drift, so the source carries on with its other units.
    fn pull(&self, web: &dyn Fetch, unit: &Unit<Self::Key>) -> Result<Reply, String> {
        let reply = match &unit.post {
            Some(body) => web.post_json(&unit.url, body, &unit.headers),
            None => web.get(&unit.url, &unit.headers),
        };
        reply.and_then(|reply| ok_reply(&unit.url, reply))
    }
    /// The URL of the unit's next page, or `None` when this page, the `page`th from 1,
    /// is the last one needed. An error says why the unit could not be read in full.
    fn next_page(
        &self,
        _unit: &Unit<Self::Key>,
        _reply: &Reply,
        _page: usize,
        _since: Date,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }
    /// Splits a unit's body into raw items. A body that is not in the expected
    /// form is a drift for the whole source.
    fn split(&self, unit: &Unit<Self::Key>, body: &str) -> Result<Vec<Self::Raw>, Drift>;
    /// Checks one raw item against the contract. A missing required field is a
    /// drift, never a default.
    fn parse(&self, raw: &Self::Raw) -> Result<Self::Typed, Drift>;
    /// One checked item to a candidate or a lead, or the reason it is refused.
    fn normalise(&self, item: &Self::Typed, since: Date) -> Result<Outcome, &'static str>;
}

/// Runs one source end to end: every unit in order, every item through the
/// contract, and the quarantine rule. A split failure quarantines at once and
/// stops the source; item drift quarantines when it passes `DRIFT_PERCENT`.
/// A quarantined source keeps its counts and errors but none of its items.
pub fn run_source<S: Source>(source: &S, web: &dyn Fetch, since: Date) -> SourceRun {
    let mut run = SourceRun::new(source.name());
    let mut found = Vec::new();
    let mut leads = Vec::new();
    let mut withdrawals = Vec::new();
    let mut seen = 0usize;
    let mut drifted = 0usize;
    let mut first_item_drift: Option<Drift> = None;
    let mut contract_break: Option<Drift> = None;
    'units: for mut unit in source.units() {
        let mut page = 1;
        loop {
            let reply = match source.pull(web, &unit) {
                Ok(reply) => reply,
                Err(reason) => {
                    run.errors.push(format!("{}: {reason}", unit.label));
                    break;
                }
            };
            let raws = match source.split(&unit, &reply.body) {
                Ok(raws) => raws,
                Err(drift) => {
                    run.errors.push(format!("{}: {}", unit.label, drift.reason));
                    contract_break = Some(drift);
                    break 'units;
                }
            };
            run.fetched += raws.len();
            for raw in &raws {
                seen += 1;
                match source.parse(raw) {
                    Ok(item) => match source.normalise(&item, since) {
                        Ok(Outcome::Candidate(c)) => found.push(*c),
                        Ok(Outcome::Lead(text)) => leads.push(text),
                        Ok(Outcome::Withdrawal(w)) => withdrawals.push(w),
                        Err(reason) => run.skips.add(reason),
                    },
                    Err(drift) => {
                        drifted += 1;
                        run.errors.push(format!("{}: {}", unit.label, drift.reason));
                        first_item_drift.get_or_insert(drift);
                    }
                }
            }
            if over_the_limit(drifted, seen) {
                break 'units;
            }
            match source.next_page(&unit, &reply, page, since) {
                Ok(Some(url)) => unit.url = url,
                Ok(None) => break,
                Err(reason) => {
                    run.errors.push(format!("{}: {reason}", unit.label));
                    break;
                }
            }
            page += 1;
        }
    }
    let cause = match (contract_break, first_item_drift) {
        (Some(drift), _) => Some(drift),
        (None, Some(drift)) if over_the_limit(drifted, seen) => Some(drift),
        _ => None,
    };
    match cause {
        Some(drift) => {
            run.quarantine = Some(Quarantine {
                source: source.id().to_string(),
                field: drift.field,
                reason: format!("{}; {}", source.contract().shape, drift.reason),
            });
        }
        None => {
            run.found = found;
            run.leads = leads;
            run.withdrawals = withdrawals;
        }
    }
    run
}

/// Whether the drifted items are more than `DRIFT_PERCENT` of the seen items.
fn over_the_limit(drifted: usize, seen: usize) -> bool {
    drifted * 100 > DRIFT_PERCENT * seen
}

#[cfg(test)]
mod tests {
    use super::super::fetch::canned::Canned;
    use super::*;
    use serde::Deserialize;

    const SHAPE: Contract = Contract {
        shape: "a test shape",
    };

    fn since() -> Date {
        Date::parse("2000-01-01").unwrap()
    }

    #[derive(Deserialize)]
    struct Listed {
        items: Vec<serde_json::Value>,
    }

    #[derive(Deserialize)]
    struct Text {
        #[allow(dead_code)]
        text: String,
    }

    /// A source whose answer is `{"items": [{"text": ..}, ..]}`. Its items are
    /// refused, kept as leads, or refused as "no candidate", by their text.
    struct Probe;

    impl Source for Probe {
        type Raw = serde_json::Value;
        type Typed = String;
        type Key = ();

        fn id(&self) -> &'static str {
            "probe"
        }
        fn name(&self) -> &'static str {
            "Probe source"
        }
        fn contract(&self) -> &Contract {
            &SHAPE
        }
        fn units(&self) -> Vec<Unit<()>> {
            vec![Unit {
                key: (),
                label: "probe unit".into(),
                url: "https://probe.example/list".into(),
                headers: vec![],
                post: None,
            }]
        }
        fn split(&self, _unit: &Unit<()>, body: &str) -> Result<Vec<serde_json::Value>, Drift> {
            let listed: Listed = serde_json::from_str(body)
                .map_err(|e| Drift::new(&e, format!("not in the expected form ({e})")))?;
            Ok(listed.items)
        }
        fn parse(&self, raw: &serde_json::Value) -> Result<String, Drift> {
            let text: Text = serde_json::from_value(raw.clone()).map_err(|e| Drift::item(&e))?;
            Ok(text.text)
        }
        fn normalise(&self, item: &String, _since: Date) -> Result<Outcome, &'static str> {
            match item.as_str() {
                "lead" => Ok(Outcome::Lead("a lead".into())),
                "refuse" => Err("refused in the test"),
                _ => Err("no candidate in the test"),
            }
        }
    }

    /// An answer with `good` items of text "lead" and `bad` items with no text.
    fn answer(good: usize, bad: usize) -> String {
        let mut list: Vec<String> = (0..good)
            .map(|_| "{\"text\":\"lead\"}".to_string())
            .collect();
        list.extend((0..bad).map(|_| "{\"other\":1}".to_string()));
        format!("{{\"items\":[{}]}}", list.join(","))
    }

    fn run_with(body: &str) -> SourceRun {
        let fetch = Canned::new(vec![("https://probe.example/", 200, body)]);
        run_source(&Probe, &fetch, since())
    }

    #[test]
    fn a_missing_field_is_named_and_other_errors_are_not_guessed() {
        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct Needs {
            ghsa_id: String,
        }
        let missing = serde_json::from_str::<Needs>("{}").unwrap_err();
        assert_eq!(Drift::new(&missing, "r".into()).field, "ghsa_id");
        let wrong = serde_json::from_str::<Needs>("{\"ghsa_id\": 3}").unwrap_err();
        let named = Drift::new(&wrong, "r".into()).field;
        assert!(named.starts_with("invalid type"), "{named}");
        assert!(!named.contains(" at line"), "{named}");
        assert!(Drift::item(&missing)
            .reason
            .starts_with("an item is not in the expected form"));
    }

    #[test]
    fn the_drift_limit_is_strictly_over_five_percent() {
        assert!(!over_the_limit(0, 0));
        assert!(!over_the_limit(5, 100));
        assert!(over_the_limit(6, 100));
        assert!(over_the_limit(1, 10));
    }

    #[test]
    fn a_healthy_source_counts_its_refusals_and_keeps_its_leads() {
        let body = "{\"items\":[{\"text\":\"refuse\"},{\"text\":\"lead\"},{\"text\":\"other\"}]}";
        let run = run_with(body);
        assert!(run.errors.is_empty());
        assert!(run.quarantine.is_none());
        assert_eq!(run.fetched, 3);
        assert_eq!(run.leads, vec!["a lead".to_string()]);
        assert_eq!(run.skips.total(), 2);
        assert_eq!(run.name, "Probe source");
    }

    #[test]
    fn a_body_outside_the_contract_quarantines_and_stops_the_source() {
        let run = run_with("[1]");
        let quarantine = run.quarantine.expect("the source is quarantined");
        assert_eq!(quarantine.source, "probe");
        assert!(quarantine
            .reason
            .starts_with("a test shape; not in the expected form"));
        assert!(run.errors[0].starts_with("probe unit: not in the expected form"));
        assert!(run.found.is_empty() && run.leads.is_empty());
    }

    #[test]
    fn item_drift_under_the_limit_keeps_the_good_items() {
        let run = run_with(&answer(30, 1));
        assert!(run.quarantine.is_none());
        assert_eq!(run.leads.len(), 30);
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
        assert!(
            run.errors[0].contains("missing field `text`"),
            "{:?}",
            run.errors
        );
    }

    #[test]
    fn item_drift_over_the_limit_quarantines_and_drops_the_items() {
        let run = run_with(&answer(10, 1));
        let quarantine = run.quarantine.expect("the source is quarantined");
        assert_eq!(quarantine.field, "text");
        assert!(
            quarantine.reason.contains("missing field `text`"),
            "{}",
            quarantine.reason
        );
        assert!(run.leads.is_empty());
        assert_eq!(run.errors.len(), 1, "{:?}", run.errors);
    }

    #[test]
    fn a_failing_unit_is_named_and_the_source_carries_on() {
        let fetch = Canned::new(vec![]).with_error(Canned::failing(
            "https://probe.example/",
            "connection reset",
        ));
        let run = run_source(&Probe, &fetch, since());
        assert_eq!(run.errors, vec!["probe unit: connection reset".to_string()]);
        assert!(run.quarantine.is_none());
    }

    #[test]
    fn the_default_pull_posts_when_a_body_is_given() {
        let fetch = Canned::new(vec![("https://probe.example/", 200, "{}")]);
        let unit = Unit {
            key: (),
            label: "post".into(),
            url: "https://probe.example/post".into(),
            headers: vec![("Accept", "application/json".to_string())],
            post: Some("{\"q\":1}".into()),
        };
        assert_eq!(Probe.pull(&fetch, &unit).unwrap().body, "{}");
        let get = Unit { post: None, ..unit };
        assert_eq!(Probe.pull(&fetch, &get).unwrap().body, "{}");
        let status = Canned::new(vec![("https://probe.example/", 500, "boom")]);
        assert!(Probe.pull(&status, &get).unwrap_err().contains("HTTP 500"));
    }

    #[test]
    fn the_agent_gate_matches_its_words_in_any_case() {
        assert!(passes_agent_gate("A Malicious MCP server"));
        assert!(passes_agent_gate("GGUF loader"));
        assert!(passes_agent_gate("Skills marketplace"));
        assert!(!passes_agent_gate("Tidy formatter for CSS"));
    }
}
