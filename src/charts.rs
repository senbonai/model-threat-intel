//! Draws the README charts as small SVG files, one light and one dark copy of each.
//!
//! The charts are drawn from per partition counts ([`Counts`]), merged by adding.
//! They never read the records a second time, so a build with many months does
//! not reload the archive to draw them. Nothing here reads the clock or a font
//! file, so the same counts always give the same bytes.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::evidence::FIRST_PARTY;
use crate::record::Record;

/// The time to report buckets, as `(key, label)`. The key is what `dist/index.json` uses.
pub const BUCKETS: [(&str, &str); 5] = [
    ("0", "0 days"),
    ("1-7", "1 to 7 days"),
    ("8-30", "8 to 30 days"),
    ("31-90", "31 to 90 days"),
    ("over-90", "Over 90 days"),
];

/// The record statuses, in the order the status chart shows them. Any other status is
/// shown after these, in name order.
const STATUSES: [&str; 4] = ["live", "disabled", "removed", "unknown"];

const LEFT: usize = 24;
const TOP: usize = 56;
const BOTTOM: usize = 300;
const COLUMN_SLOT: usize = 56;
const COLUMN_MIN_WIDTH: usize = 480;
const COLUMN_HEIGHT: usize = 340;
const ROW_WIDTH: usize = 640;
const ROW_HEIGHT: usize = 26;
const ROW_LABEL_WIDTH: usize = 220;

/// The counts for one partition (one month). Every field adds up across partitions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counts {
    /// How many records name each category. A record with two categories counts in both.
    pub categories: BTreeMap<String, usize>,
    /// Records whose source is Senbonzakura's own, with no vendor counts.
    pub reported_by_us: usize,
    /// Records per status, as of their `status_checked` date.
    pub status: BTreeMap<String, usize>,
    /// Our own reports by [`BUCKETS`] index: days from `first_seen` to `disclosed`.
    pub time_to_report: [usize; 5],
    /// Records that are withdrawn.
    pub withdrawn: usize,
    /// The same totals split by the calendar month of each record's date. A week can straddle
    /// two months, so the charts sum these rather than the partitions.
    pub months: BTreeMap<String, MonthCounts>,
}

/// The totals for one calendar month, summed over every partition whose records fall in it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MonthCounts {
    pub rows: usize,
    pub reported_by_us: usize,
    pub withdrawn: usize,
}

impl Counts {
    /// The counts for the records in one partition. A first party record whose
    /// `disclosed` day comes before its `first_seen` day is refused, because the
    /// time to report would be negative.
    pub fn from_records(records: &[&Record]) -> Result<Counts, String> {
        let mut counts = Counts::default();
        for record in records {
            let month = counts.months.entry(record.date.month_folder()).or_default();
            month.rows += 1;
            month.withdrawn += usize::from(record.withdrawn);
            month.reported_by_us +=
                usize::from(record.sources.iter().any(|s| s.publisher == FIRST_PARTY));
            for category in &record.categories {
                *counts.categories.entry(category.clone()).or_insert(0) += 1;
            }
            *counts.status.entry(record.status.clone()).or_insert(0) += 1;
            if record.withdrawn {
                counts.withdrawn += 1;
            }
            if record.sources.iter().any(|s| s.publisher == FIRST_PARTY) {
                counts.reported_by_us += 1;
                if let Some(seen) = &record.first_seen {
                    let days = record.disclosed.days_since_epoch() - seen.day.days_since_epoch();
                    if days < 0 {
                        return Err(format!(
                            "record {} was disclosed {} days before its first_seen day {}",
                            record.id, -days, seen.day
                        ));
                    }
                    counts.time_to_report[bucket(days)] += 1;
                }
            }
        }
        Ok(counts)
    }

    /// Adds another partition's counts to these.
    pub fn merge(&mut self, other: &Counts) {
        for (category, count) in &other.categories {
            *self.categories.entry(category.clone()).or_insert(0) += count;
        }
        for (status, count) in &other.status {
            *self.status.entry(status.clone()).or_insert(0) += count;
        }
        self.reported_by_us += other.reported_by_us;
        self.withdrawn += other.withdrawn;
        for (total, count) in self.time_to_report.iter_mut().zip(other.time_to_report) {
            *total += count;
        }
        for (month, counts) in &other.months {
            let total = self.months.entry(month.clone()).or_default();
            total.rows += counts.rows;
            total.reported_by_us += counts.reported_by_us;
            total.withdrawn += counts.withdrawn;
        }
    }

    /// The counts as they are written into `dist/index.json`.
    pub fn to_json(&self) -> Value {
        let mut time = Map::new();
        for ((key, _), count) in BUCKETS.iter().zip(self.time_to_report) {
            time.insert((*key).to_string(), json!(count));
        }
        let mut months = Map::new();
        for (month, counts) in &self.months {
            months.insert(
                month.clone(),
                json!({"rows": counts.rows, "reported_by_us": counts.reported_by_us, "withdrawn": counts.withdrawn}),
            );
        }
        json!({
            "categories": self.categories,
            "reported_by_us": self.reported_by_us,
            "status": self.status,
            "time_to_report": time,
            "withdrawn": self.withdrawn,
            "months": months,
        })
    }
}

/// The bucket index for a number of days, with the same edges as [`BUCKETS`].
fn bucket(days: i64) -> usize {
    match days {
        0 => 0,
        1..=7 => 1,
        8..=30 => 2,
        31..=90 => 3,
        _ => 4,
    }
}

/// One chart: either bars over months, or one bar per named row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chart {
    Columns {
        title: &'static str,
        labels: Vec<String>,
        values: Vec<usize>,
    },
    Rows {
        title: &'static str,
        rows: Vec<(String, usize)>,
    },
}

/// The charts, as `(file name, chart)`, in the order they are written.
pub fn charts(parts: &[Counts]) -> Vec<(&'static str, Chart)> {
    let mut total = Counts::default();
    for part in parts {
        total.merge(part);
    }
    let labels: Vec<String> = total.months.keys().cloned().collect();
    let per_month = |pick: fn(&MonthCounts) -> usize| -> Vec<usize> {
        total.months.values().map(pick).collect()
    };

    let mut categories: Vec<(String, usize)> = total
        .categories
        .iter()
        .map(|(id, count)| (id.clone(), *count))
        .collect();
    categories.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut status: Vec<(String, usize)> = STATUSES
        .iter()
        .map(|s| (capitalise(s), total.status.get(*s).copied().unwrap_or(0)))
        .collect();
    for (name, count) in &total.status {
        if !STATUSES.contains(&name.as_str()) {
            status.push((capitalise(name), *count));
        }
    }

    let time: Vec<(String, usize)> = BUCKETS
        .iter()
        .zip(total.time_to_report)
        .map(|((_, label), count)| ((*label).to_string(), count))
        .collect();

    vec![
        (
            "records-by-month",
            Chart::Columns {
                title: "Records by month",
                labels: labels.clone(),
                values: per_month(|c| c.rows),
            },
        ),
        (
            "categories",
            Chart::Rows {
                title: "Records by category",
                rows: categories,
            },
        ),
        (
            "reported-by-us",
            Chart::Columns {
                title: "Reported by Senbonzakura",
                labels: labels.clone(),
                values: per_month(|c| c.reported_by_us),
            },
        ),
        (
            "still-up",
            Chart::Rows {
                title: "Still up",
                rows: status,
            },
        ),
        (
            "time-to-report",
            Chart::Rows {
                title: "Time to report",
                rows: time,
            },
        ),
        (
            "withdrawn",
            Chart::Columns {
                title: "Withdrawn records",
                labels,
                values: per_month(|c| c.withdrawn),
            },
        ),
    ]
}

impl Chart {
    /// Whether any value is above zero. A chart without one is left out.
    fn has_data(&self) -> bool {
        match self {
            Chart::Columns { values, .. } => values.iter().any(|value| *value > 0),
            Chart::Rows { rows, .. } => rows.iter().any(|(_, value)| *value > 0),
        }
    }
}

/// The charts that have something to show, in the order they are written.
fn charts_with_data(parts: &[Counts]) -> impl Iterator<Item = (&'static str, Chart)> {
    charts(parts)
        .into_iter()
        .filter(|(_, chart)| chart.has_data())
}

/// The names of the charts that [`render`] draws.
pub fn shown(parts: &[Counts]) -> Vec<&'static str> {
    charts_with_data(parts).map(|(name, _)| name).collect()
}

/// Every chart with a value above zero, as `dist/charts/<name>-light.svg` and
/// `-dark.svg`, keyed by path relative to the archive root.
pub fn render(parts: &[Counts]) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for (name, chart) in charts_with_data(parts) {
        for palette in [LIGHT, DARK] {
            files.insert(
                format!("dist/charts/{name}-{}.svg", palette.variant),
                draw(&chart, palette),
            );
        }
    }
    files
}

#[derive(Debug, Clone, Copy)]
struct Palette {
    variant: &'static str,
    background: &'static str,
    ink: &'static str,
    muted: &'static str,
    bar: &'static str,
}

const LIGHT: Palette = Palette {
    variant: "light",
    background: "#ffffff",
    ink: "#1f2328",
    muted: "#656d76",
    bar: "#0969da",
};

const DARK: Palette = Palette {
    variant: "dark",
    background: "#0d1117",
    ink: "#e6edf3",
    muted: "#9198a1",
    bar: "#4493f8",
};

fn draw(chart: &Chart, palette: Palette) -> String {
    match chart {
        Chart::Columns {
            title,
            labels,
            values,
        } => columns(title, labels, values, palette),
        Chart::Rows { title, rows } => rows_chart(title, rows, palette),
    }
}

fn columns(title: &str, labels: &[String], values: &[usize], palette: Palette) -> String {
    let count = labels.len();
    let width = COLUMN_MIN_WIDTH.max(2 * LEFT + count * COLUMN_SLOT);
    let mut svg = Svg::new(width, COLUMN_HEIGHT, title, palette);
    let slot = (width - 2 * LEFT) / count.max(1);
    let max = values.iter().copied().max().unwrap_or(0).max(1);
    let plot_height = BOTTOM - TOP;
    svg.rect(LEFT, BOTTOM, width - 2 * LEFT, 1, palette.muted);
    for (i, (label, value)) in labels.iter().zip(values).enumerate() {
        let bar_width = slot * 3 / 5;
        let x = LEFT + i * slot + (slot - bar_width) / 2;
        let height = value * plot_height / max;
        svg.rect(x, BOTTOM - height, bar_width, height, palette.bar);
        svg.text(
            x + bar_width / 2,
            BOTTOM - height - 6,
            "middle",
            &value.to_string(),
            palette.ink,
        );
        svg.text(
            LEFT + i * slot + slot / 2,
            BOTTOM + 20,
            "middle",
            label,
            palette.muted,
        );
    }
    svg.finish()
}

fn rows_chart(title: &str, rows: &[(String, usize)], palette: Palette) -> String {
    let height = (TOP + rows.len() * ROW_HEIGHT + 24).max(96);
    let mut svg = Svg::new(ROW_WIDTH, height, title, palette);
    let bar_space = ROW_WIDTH - ROW_LABEL_WIDTH - 56;
    let max = rows.iter().map(|(_, v)| *v).max().unwrap_or(0).max(1);
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = TOP + i * ROW_HEIGHT;
        let bar_width = value * bar_space / max;
        svg.text(LEFT, y + 17, "start", label, palette.ink);
        svg.rect(ROW_LABEL_WIDTH, y + 4, bar_width, 16, palette.bar);
        svg.text(
            ROW_LABEL_WIDTH + bar_width + 6,
            y + 17,
            "start",
            &value.to_string(),
            palette.ink,
        );
    }
    svg.finish()
}

/// A growing SVG document with the chart's background and title.
struct Svg {
    width: usize,
    height: usize,
    body: String,
}

impl Svg {
    fn new(width: usize, height: usize, title: &str, palette: Palette) -> Svg {
        let mut svg = Svg {
            width,
            height,
            body: String::new(),
        };
        svg.rect(0, 0, width, height, palette.background);
        svg.label(LEFT, 30, "start", title, palette.ink, (16, 600));
        svg
    }

    fn rect(&mut self, x: usize, y: usize, width: usize, height: usize, fill: &str) {
        self.body.push_str(&format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" fill=\"{fill}\"/>\n"
        ));
    }

    fn text(&mut self, x: usize, y: usize, anchor: &str, text: &str, fill: &str) {
        self.label(x, y, anchor, text, fill, (13, 400));
    }

    /// One text node. `font` is the font size and the font weight.
    fn label(
        &mut self,
        x: usize,
        y: usize,
        anchor: &str,
        text: &str,
        fill: &str,
        font: (usize, usize),
    ) {
        let (size, weight) = font;
        self.body.push_str(&format!(
            "<text x=\"{x}\" y=\"{y}\" text-anchor=\"{anchor}\" fill=\"{fill}\" font-family=\"system-ui, -apple-system, Segoe UI, sans-serif\" font-size=\"{size}\" font-weight=\"{weight}\">{}</text>\n",
            xml(text)
        ));
    }

    fn finish(self) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n{}</svg>\n",
            self.body,
            w = self.width,
            h = self.height
        )
    }
}

/// Escapes text for an SVG text node or attribute.
fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// The first letter in upper case, the rest as they are.
fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{self, tests::GOOD};

    /// A record from the shared fixture, with `edit` added to its header.
    fn parsed(edit: &str) -> Record {
        record::parse(&GOOD.replace("disputed = false\n", &format!("disputed = false\n{edit}")))
            .unwrap()
    }

    /// Like [`parsed`], but the source is Senbonzakura's own.
    fn ours(edit: &str) -> Record {
        record::parse(
            &GOOD
                .replace(
                    "publisher = \"Example Labs\"",
                    &format!("publisher = \"{FIRST_PARTY}\""),
                )
                .replace("disputed = false\n", &format!("disputed = false\n{edit}")),
        )
        .unwrap()
    }

    fn month(name: &str, rows: usize, counts: Counts) -> Counts {
        let mut counts = counts;
        counts.months.insert(
            name.into(),
            MonthCounts {
                rows,
                ..MonthCounts::default()
            },
        );
        counts
    }

    #[test]
    fn counts_read_each_axis_from_the_records() {
        let plain = parsed("");
        let seen = ours("first_seen = 2026-11-25T10:00:00Z\n");
        let counts = Counts::from_records(&[&plain, &seen]).unwrap();
        assert_eq!(counts.categories.get("MT-EXEC-DESERIALISE"), Some(&2));
        assert_eq!(counts.reported_by_us, 1);
        assert_eq!(counts.status.get("unknown"), Some(&2));
        assert_eq!(counts.time_to_report, [0, 1, 0, 0, 0]);
        assert_eq!(counts.withdrawn, 0);
    }

    #[test]
    fn a_withdrawn_record_is_counted_as_withdrawn() {
        let mut withdrawn = parsed("");
        withdrawn.withdrawn = true;
        withdrawn.withdrawn_on = Some(withdrawn.date);
        assert_eq!(Counts::from_records(&[&withdrawn]).unwrap().withdrawn, 1);
    }

    #[test]
    fn time_to_report_needs_a_first_party_record_with_a_first_seen_day() {
        let ours_unseen = ours("");
        let third_party_seen = parsed("first_seen = 2026-11-27T00:00:00Z\n");
        let counts = Counts::from_records(&[&ours_unseen, &third_party_seen]).unwrap();
        assert_eq!(counts.time_to_report, [0; 5]);
        assert_eq!(counts.reported_by_us, 1);
    }

    #[test]
    fn a_disclosure_before_the_first_sighting_is_refused() {
        let found = ours("first_seen = 2026-12-01T00:00:00Z\n");
        let err = Counts::from_records(&[&found]).unwrap_err();
        assert!(err.contains("was disclosed 4 days before its first_seen day 2026-12-01"));
    }

    #[test]
    fn a_long_delay_lands_in_the_last_bucket() {
        let late = ours("first_seen = 2026-08-01T00:00:00Z\n");
        assert_eq!(
            Counts::from_records(&[&late]).unwrap().time_to_report,
            [0, 0, 0, 0, 1]
        );
    }

    #[test]
    fn each_bucket_edge_falls_in_the_right_bucket() {
        let cases = [
            (0, 0),
            (1, 1),
            (7, 1),
            (8, 2),
            (30, 2),
            (31, 3),
            (90, 3),
            (91, 4),
        ];
        for (days, index) in cases {
            assert_eq!(bucket(days), index, "{days} days");
        }
    }

    #[test]
    fn merging_adds_every_axis() {
        let mut total = Counts::default();
        let mut one = Counts::default();
        one.categories.insert("MT-X".into(), 2);
        one.status.insert("live".into(), 1);
        one.reported_by_us = 1;
        one.withdrawn = 1;
        one.time_to_report = [1, 0, 2, 0, 0];
        total.merge(&one);
        total.merge(&one);
        assert_eq!(total.categories.get("MT-X"), Some(&4));
        assert_eq!(total.status.get("live"), Some(&2));
        assert_eq!(total.reported_by_us, 2);
        assert_eq!(total.withdrawn, 2);
        assert_eq!(total.time_to_report, [2, 0, 4, 0, 0]);
    }

    #[test]
    fn counts_serialise_with_every_axis_named() {
        let counts = Counts {
            time_to_report: [1, 2, 3, 4, 5],
            ..Default::default()
        };
        let value = counts.to_json();
        assert_eq!(value["time_to_report"]["0"], 1);
        assert_eq!(value["time_to_report"]["1-7"], 2);
        assert_eq!(value["time_to_report"]["8-30"], 3);
        assert_eq!(value["time_to_report"]["31-90"], 4);
        assert_eq!(value["time_to_report"]["over-90"], 5);
        assert_eq!(value["reported_by_us"], 0);
        assert_eq!(value["withdrawn"], 0);
        assert!(value["categories"].is_object());
        assert!(value["status"].is_object());
    }

    #[test]
    fn categories_sort_by_count_then_name_and_status_keeps_its_order() {
        let mut counts = Counts::default();
        counts.categories.insert("MT-B".into(), 2);
        counts.categories.insert("MT-A".into(), 2);
        counts.categories.insert("MT-C".into(), 5);
        counts.status.insert("zombie".into(), 1);
        counts.status.insert("live".into(), 4);
        let files = charts(&[month("2026-12", 9, counts)]);
        let Chart::Rows { rows, .. } = &files[1].1 else {
            panic!("the category chart is a row chart");
        };
        let order: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(order, ["MT-C", "MT-A", "MT-B"]);
        let Chart::Rows { rows, .. } = &files[3].1 else {
            panic!("the status chart is a row chart");
        };
        let names: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["Live", "Disabled", "Removed", "Unknown", "Zombie"]);
    }

    fn every_axis() -> Counts {
        Counts {
            categories: BTreeMap::from([("MT-X".to_string(), 1)]),
            reported_by_us: 1,
            status: BTreeMap::from([("live".to_string(), 1)]),
            time_to_report: [0, 1, 0, 0, 0],
            withdrawn: 1,
            months: BTreeMap::from([(
                "2026-11".to_string(),
                MonthCounts {
                    rows: 3,
                    reported_by_us: 1,
                    withdrawn: 1,
                },
            )]),
        }
    }

    #[test]
    fn render_writes_a_light_and_a_dark_file_for_each_chart_with_data() {
        let months = [every_axis()];
        let files = render(&months);
        assert_eq!(files.len(), 12);
        let names = [
            "records-by-month",
            "categories",
            "reported-by-us",
            "still-up",
            "time-to-report",
            "withdrawn",
        ];
        assert_eq!(shown(&months), names);
        for name in names {
            assert!(
                files.contains_key(&format!("dist/charts/{name}-light.svg")),
                "{name}"
            );
            assert!(
                files.contains_key(&format!("dist/charts/{name}-dark.svg")),
                "{name}"
            );
        }
    }

    #[test]
    fn a_chart_with_only_zero_values_is_left_out() {
        let months = [month("2026-11", 3, Counts::default())];
        assert_eq!(shown(&months), ["records-by-month"]);
        let files = render(&months);
        let keys: Vec<&String> = files.keys().collect();
        assert_eq!(
            keys,
            [
                "dist/charts/records-by-month-dark.svg",
                "dist/charts/records-by-month-light.svg"
            ]
        );
    }

    #[test]
    fn two_renders_give_the_same_bytes() {
        let months = [
            month("2026-10", 5, Counts::default()),
            month("2026-11", 2, Counts::default()),
        ];
        assert_eq!(render(&months), render(&months));
    }

    #[test]
    fn light_and_dark_differ_only_in_their_colours() {
        let files = render(&[month("2026-11", 3, Counts::default())]);
        let light = &files["dist/charts/records-by-month-light.svg"];
        let dark = &files["dist/charts/records-by-month-dark.svg"];
        assert!(light.contains("#ffffff") && dark.contains("#0d1117"));
        assert_eq!(
            light
                .replace("#ffffff", "#0d1117")
                .replace("#1f2328", "#e6edf3")
                .replace("#0969da", "#4493f8")
                .replace("#656d76", "#9198a1"),
            *dark
        );
    }

    #[test]
    fn a_column_bar_is_scaled_to_the_largest_value() {
        let months = [
            month("2026-10", 4, Counts::default()),
            month("2026-11", 2, Counts::default()),
        ];
        let svg = render(&months)["dist/charts/records-by-month-light.svg"].clone();
        // The plot is 244 pixels high, so the largest bar fills it and the half bar is half.
        assert!(svg.contains("height=\"244\""), "{svg}");
        assert!(svg.contains("height=\"122\""), "{svg}");
    }

    #[test]
    fn an_empty_archive_has_no_charts() {
        assert!(render(&[]).is_empty());
        assert!(shown(&[]).is_empty());
    }

    #[test]
    fn a_zero_row_chart_draws_its_zero_bars_without_dividing_by_zero() {
        let svg = columns("Empty", &["2026-01".into()], &[0], LIGHT);
        assert!(svg.contains("height=\"0\""));
        assert!(svg.contains(">0</text>"));
    }

    #[test]
    fn the_title_sets_its_size_and_weight_once() {
        let svg = rows_chart("Title", &[("a".into(), 1)], LIGHT);
        let title = svg.lines().find(|line| line.contains(">Title<")).unwrap();
        assert_eq!(title.matches("font-size=").count(), 1, "{title}");
        assert_eq!(title.matches("font-weight=").count(), 1, "{title}");
        assert!(title.contains("font-size=\"16\" font-weight=\"600\""));
    }

    #[test]
    fn text_is_escaped_for_xml() {
        assert_eq!(
            xml("a & <b> \"c\" 'd'"),
            "a &amp; &lt;b&gt; &quot;c&quot; &apos;d&apos;"
        );
        let svg = rows_chart("Title & more", &[("<tag>".into(), 1)], LIGHT);
        assert!(svg.contains("&lt;tag&gt;"));
        assert!(svg.contains("Title &amp; more"));
    }

    #[test]
    fn capitalise_upper_cases_the_first_letter_only() {
        assert_eq!(capitalise("live"), "Live");
        assert_eq!(capitalise("Live"), "Live");
        assert_eq!(capitalise(""), "");
    }
}
