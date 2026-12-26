//! Renders the generated files from the validated records. Output depends
//! only on the records and the taxonomy, so the same input gives the same bytes.
//!
//! The records are read one at a time in date then id order, and each month's
//! files are emitted as soon as the month is complete, so a whole archive is
//! never held in memory at once.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::charts;
use crate::date::Date;
use crate::indicators::Indicators;
use crate::record::Record;
use crate::source::FsRecords;
use crate::taxonomy::Taxonomy;
use crate::validate;
use crate::Problem;

pub const BEGIN_MARKER: &str = "<!-- BEGIN:generated -->";
pub const END_MARKER: &str = "<!-- END:generated -->";
const NEWEST: usize = 20;
const CSV_HEADER: &str = "id,kind,date,title,categories,layer,severity,confidence,real_harm,poc,status,status_checked,subjects,sources";

/// The number of days, counted back from the newest record, that `dist/feed-recent.json` holds.
pub const RECENT_DAYS: i64 = 90;

/// The largest generated file the build will write. Past this size a file is too big to review
/// or to host comfortably, so the build splits the records further instead.
pub const MAX_GENERATED_BYTES: usize = 10_000_000;

/// Where generated files go as they are produced.
pub trait Sink {
    /// Takes one generated file, by its path relative to the archive root.
    fn emit(&mut self, relative: &str, text: String) -> Result<(), String>;
}

/// Keeps every generated file in memory, keyed by its relative path.
#[derive(Default)]
pub struct MemorySink(pub BTreeMap<String, String>);

impl Sink for MemorySink {
    fn emit(&mut self, relative: &str, text: String) -> Result<(), String> {
        self.0.insert(relative.to_string(), text);
        Ok(())
    }
}

/// Writes each generated file under `root`, which is a staging folder, creating folders as needed.
pub struct DirSink {
    root: PathBuf,
}

impl DirSink {
    pub fn new(root: PathBuf) -> Self {
        DirSink { root }
    }
}

impl Sink for DirSink {
    fn emit(&mut self, relative: &str, text: String) -> Result<(), String> {
        if text.len() > MAX_GENERATED_BYTES {
            return Err(format!(
                "{relative} is {} bytes, over the {MAX_GENERATED_BYTES} byte limit; split the records into smaller files",
                text.len()
            ));
        }
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
}

/// Totals over a set of records. The stats file and the README are both made from these,
/// and each month's totals are merged into the archive's.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    count: usize,
    proofs: usize,
    by_kind: BTreeMap<String, usize>,
    /// Every listed category, so a record that lists one twice counts twice, as the stats file always has.
    by_category: BTreeMap<String, usize>,
    /// The records that list each category, once per record.
    in_category: BTreeMap<String, usize>,
    by_layer: BTreeMap<String, usize>,
    by_severity: BTreeMap<String, usize>,
    by_confidence: BTreeMap<String, usize>,
    by_real_harm: BTreeMap<String, usize>,
    by_status: BTreeMap<String, usize>,
    by_month: BTreeMap<String, usize>,
    /// The newest status check among the records.
    issued: Option<Date>,
}

fn bump(counts: &mut BTreeMap<String, usize>, key: &str) {
    *counts.entry(key.to_string()).or_insert(0) += 1;
}

fn add_counts(into: &mut BTreeMap<String, usize>, from: BTreeMap<String, usize>) {
    for (key, value) in from {
        *into.entry(key).or_insert(0) += value;
    }
}

impl Tally {
    /// Counts one record.
    pub fn add(&mut self, r: &Record) {
        self.count += 1;
        if r.poc {
            self.proofs += 1;
        }
        bump(&mut self.by_kind, &r.kind);
        for category in &r.categories {
            bump(&mut self.by_category, category);
        }
        let mut distinct: Vec<&String> = r.categories.iter().collect();
        distinct.sort();
        distinct.dedup();
        for category in distinct {
            bump(&mut self.in_category, category);
        }
        bump(&mut self.by_layer, &r.layer);
        bump(&mut self.by_severity, &r.severity);
        bump(&mut self.by_confidence, &r.confidence);
        bump(&mut self.by_real_harm, &r.real_harm);
        bump(&mut self.by_status, &r.status);
        bump(&mut self.by_month, &r.date.month_folder());
        self.issued = self.issued.max(Some(r.status_checked));
    }

    /// Adds another set of totals to this one.
    pub fn merge(&mut self, other: Tally) {
        self.count += other.count;
        self.proofs += other.proofs;
        add_counts(&mut self.by_kind, other.by_kind);
        add_counts(&mut self.by_category, other.by_category);
        add_counts(&mut self.in_category, other.in_category);
        add_counts(&mut self.by_layer, other.by_layer);
        add_counts(&mut self.by_severity, other.by_severity);
        add_counts(&mut self.by_confidence, other.by_confidence);
        add_counts(&mut self.by_real_harm, other.by_real_harm);
        add_counts(&mut self.by_status, other.by_status);
        add_counts(&mut self.by_month, other.by_month);
        self.issued = self.issued.max(other.issued);
    }

    /// The stats file: the counts by each axis.
    fn stats_json(&self) -> Result<String, String> {
        pretty(&json!({
            "count": self.count,
            "proofs_of_concept": self.proofs,
            "by_kind": self.by_kind,
            "by_category": self.by_category,
            "by_layer": self.by_layer,
            "by_severity": self.by_severity,
            "by_confidence": self.by_confidence,
            "by_real_harm": self.by_real_harm,
            "by_status": self.by_status,
            "by_month": self.by_month,
        }))
    }
}

/// The generated `docs/withdrawn.md` page: every withdrawn record, newest first.
fn withdrawn(records: &[&Record]) -> Result<String, String> {
    let mut out = String::from("# Withdrawn records\n\n");
    out.push_str("Generated by `mti build`. Do not edit this page by hand.\n\n");
    let withdrawn: Vec<&&Record> = records.iter().rev().filter(|r| r.withdrawn).collect();
    if withdrawn.is_empty() {
        out.push_str("No records have been withdrawn.\n");
        return Ok(out);
    }
    out.push_str(
        "A withdrawn record stays in the archive, so its history is kept. Its reason is in its Corrections section.\n\n",
    );
    out.push_str("| Record | Date | Withdrawn on | Kind |\n|---|---|---|---|\n");
    for r in withdrawn {
        let Some(on) = r.withdrawn_on else {
            return Err(format!(
                "record {} is withdrawn but has no withdrawn_on date",
                r.id
            ));
        };
        let link = format!("../records/{}/{}.md", r.date.month_folder(), r.id);
        out.push_str(&format!(
            "| [{}]({}) | {} | {} | {} |\n",
            table_text(&r.title),
            link,
            r.date,
            on,
            r.kind
        ));
    }
    Ok(out)
}

/// One generated partition, as listed in `dist/index.json`.
struct Partition {
    file: String,
    rows: usize,
    sha256: String,
    counts: Option<Value>,
    /// The ISO week the records fall in, such as `2026-W52`.
    week: String,
    /// For a week split into parts: this part's number and how many parts the week has.
    part: Option<(usize, usize)>,
}

impl Partition {
    fn new(file: &str, rows: usize, text: &str) -> Self {
        Partition {
            file: file.to_string(),
            rows,
            sha256: sha256_hex(text),
            counts: None,
            week: String::new(),
            part: None,
        }
    }

    /// Records the week this partition holds, and its part number when the week is split.
    fn with_week(mut self, week: &str, part: Option<(usize, usize)>) -> Self {
        self.week = week.to_string();
        self.part = part;
        self
    }

    /// Adds the partition's chart counts, which `dist/index.json` lists beside its row count.
    fn with_counts(mut self, counts: Value) -> Self {
        self.counts = Some(counts);
        self
    }
}

/// Builds the generated files from records given in date then id order, one month at a time.
pub struct Generator<'a> {
    taxonomy: &'a Taxonomy,
    readme: &'a str,
    sink: &'a mut dyn Sink,
    /// The month being collected, and its records.
    week: Option<String>,
    pending: Vec<Record>,
    partitions: Vec<Partition>,
    total: Tally,
    sources: BTreeSet<String>,
    /// The records within [`RECENT_DAYS`] of the latest record seen.
    window: VecDeque<RecentEntry>,
    /// The counts of each partition, for the charts.
    part_counts: Vec<charts::Counts>,
    /// The largest size of one generated file. A week over it is split into parts.
    limit: usize,
    /// The withdrawn records, oldest first, for the withdrawn records page.
    withdrawn: Vec<Record>,
    /// The last [`NEWEST`] records, oldest first.
    newest: VecDeque<Record>,
    last: Option<(Date, String)>,
}

impl<'a> Generator<'a> {
    pub fn new(taxonomy: &'a Taxonomy, readme: &'a str, sink: &'a mut dyn Sink) -> Self {
        Generator {
            taxonomy,
            readme,
            sink,
            week: None,
            pending: Vec::new(),
            partitions: Vec::new(),
            total: Tally::default(),
            sources: BTreeSet::new(),
            window: VecDeque::new(),
            withdrawn: Vec::new(),
            part_counts: Vec::new(),
            limit: MAX_GENERATED_BYTES,
            newest: VecDeque::new(),
            last: None,
        }
    }

    /// Splits any week whose files would pass `limit` bytes into parts. The default is the
    /// generated file limit; a smaller one is for tests of the splitting.
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Adds the next record. Records must come in date then id order.
    pub fn push(&mut self, record: Record) -> Result<(), String> {
        if let Some((date, id)) = &self.last {
            if (record.date, record.id.as_str()) < (*date, id.as_str()) {
                return Err(format!(
                    "the record {} comes after a later record; the records must be in date and id order",
                    record.id
                ));
            }
        }
        self.last = Some((record.date, record.id.clone()));
        let week = week_name(record.date);
        if self.week.as_deref() != Some(week.as_str()) {
            self.flush()?;
            self.week = Some(week);
        }
        self.pending.push(record);
        Ok(())
    }

    /// Emits the files of the week collected so far, one part at a time when it is too large.
    fn flush(&mut self) -> Result<(), String> {
        let Some(week) = self.week.take() else {
            return Ok(());
        };
        let group = std::mem::take(&mut self.pending);
        let refs: Vec<&Record> = group.iter().collect();
        let ranges = plan_parts(&refs, self.limit)?;
        let parts = ranges.len();
        for (index, range) in ranges.into_iter().enumerate() {
            let part = (parts > 1).then_some((index + 1, parts));
            let name = match part {
                Some((number, _)) => format!("{week}-{number}"),
                None => week.clone(),
            };
            let records = &refs[range];
            let feed_text = feed_lines(records);
            let csv_text = csv(records);
            let counts = charts::Counts::from_records(records)?;
            let feed_file = format!("feed/{name}.jsonl");
            let csv_file = format!("csv/{name}.csv");
            self.partitions.push(
                Partition::new(&feed_file, records.len(), &feed_text)
                    .with_week(&week, part)
                    .with_counts(counts.to_json()),
            );
            self.partitions
                .push(Partition::new(&csv_file, records.len(), &csv_text).with_week(&week, part));
            self.sink.emit(&format!("dist/{feed_file}"), feed_text)?;
            self.sink.emit(&format!("dist/{csv_file}"), csv_text)?;
            self.part_counts.push(counts);
        }
        let mut tally = Tally::default();
        for r in group {
            tally.add(&r);
            self.sources.extend(r.sources.iter().map(|s| s.url.clone()));
            if r.withdrawn {
                self.withdrawn.push(r.clone());
            }
            let cutoff = r.date.minus_days(RECENT_DAYS - 1);
            self.newest.push_back(r.clone());
            if self.newest.len() > NEWEST {
                self.newest.pop_front();
            }
            self.window.push_back(RecentEntry::of(&r));
            while self.window.front().is_some_and(|old| old.date < cutoff) {
                self.window.pop_front();
            }
        }
        self.total.merge(tally);
        Ok(())
    }

    /// Emits the archive-wide files, after every record has been pushed.
    pub fn finish(mut self) -> Result<(), String> {
        self.flush()?;
        let newest = self.last.as_ref().map(|(date, _)| *date);
        let index_text = index(self.total.count, self.partitions)?;
        self.sink.emit("dist/index.json", index_text)?;
        for (path, chart) in charts::render(&self.part_counts) {
            self.sink.emit(&path, chart)?;
        }
        let recent_text = recent(&self.window, newest, self.total.issued);
        self.sink.emit("dist/feed-recent.json", recent_text)?;
        self.sink
            .emit("dist/stats.json", self.total.stats_json()?)?;
        self.sink
            .emit("dist/sources.txt", sources_text(&self.sources))?;
        let withdrawn_records: Vec<&Record> = self.withdrawn.iter().collect();
        self.sink
            .emit("docs/withdrawn.md", withdrawn(&withdrawn_records)?)?;
        let newest_records: Vec<&Record> = self.newest.iter().collect();
        let shown = charts::shown(&self.part_counts);
        let readme_text = readme_section(
            self.readme,
            &self.total,
            &newest_records,
            self.taxonomy,
            &shown,
        )?;
        self.sink.emit("README.md", readme_text)
    }
}

/// What a streamed build found: how many records were read, and every problem with them.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Streamed {
    pub count: usize,
    pub problems: Vec<Problem>,
}

/// Reads and checks the archive under `root` one record at a time, and emits its generated
/// files as the months complete. The problems are returned, and when there are any the files
/// emitted so far are not complete, so the caller must discard them.
pub fn stream_archive(
    root: &Path,
    taxonomy: &Taxonomy,
    readme: &str,
    sink: &mut dyn Sink,
) -> Result<Streamed, String> {
    let mut generator = Generator::new(taxonomy, readme, sink);
    let mut count = 0usize;
    let mut failure: Option<String> = None;
    let problems = validate::for_each(&FsRecords::new(root), taxonomy, &mut |record| {
        count += 1;
        if failure.is_none() {
            if let Err(reason) = generator.push(record) {
                failure = Some(reason);
            }
        }
    })?;
    if !problems.is_empty() {
        return Ok(Streamed { count, problems });
    }
    if let Some(reason) = failure {
        return Err(reason);
    }
    generator.finish()?;
    Ok(Streamed { count, problems })
}

/// Every generated file, keyed by its path relative to the archive root.
///
/// The records are split by month: each month gets one JSON Lines file and one
/// CSV file, `dist/index.json` lists each of them with its row count and sha256,
/// and `dist/feed-recent.json` holds the last [`RECENT_DAYS`] days. Nothing here
/// reads the clock, so the same records always give the same bytes.
pub fn render(
    records: &[Record],
    taxonomy: &Taxonomy,
    readme: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut sorted: Vec<&Record> = records.iter().collect();
    sorted.sort_by(|a, b| (a.date, &a.id).cmp(&(b.date, &b.id)));
    let mut sink = MemorySink::default();
    let mut generator = Generator::new(taxonomy, readme, &mut sink);
    for record in sorted {
        generator.push(record.clone())?;
    }
    generator.finish()?;
    Ok(sink.0)
}

/// The name of the ISO week a day falls in, such as `2026-W52`. The year is the week-based
/// year, so the last days of December can belong to week 1 of the next year.
fn week_name(date: Date) -> String {
    let (year, week) = date.iso_week();
    format!("{year:04}-W{week:02}")
}

/// Splits a week's records into consecutive runs, so that each run's feed and CSV files both
/// stay within `limit` bytes. A week that fits is one run. The records must be in order.
fn plan_parts(records: &[&Record], limit: usize) -> Result<Vec<Range<usize>>, String> {
    let csv_head = csv(&[]).len();
    let mut runs = Vec::new();
    let mut start = 0;
    let (mut feed_size, mut csv_size) = (0, csv_head);
    for (index, record) in records.iter().enumerate() {
        let one = std::slice::from_ref(record);
        let feed_line = feed_lines(one).len();
        let csv_row = csv(one).len() - csv_head;
        if feed_line > limit || csv_head + csv_row > limit {
            return Err(format!(
                "record {} alone is over the {limit} byte limit, so it cannot be split",
                record.id
            ));
        }
        if index > start && (feed_size + feed_line > limit || csv_size + csv_row > limit) {
            runs.push(start..index);
            start = index;
            feed_size = 0;
            csv_size = csv_head;
        }
        feed_size += feed_line;
        csv_size += csv_row;
    }
    if start < records.len() {
        runs.push(start..records.len());
    }
    Ok(runs)
}

/// The lowercase hex sha256 of a text file's bytes.
fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// One JSON object per line, in the order given.
fn feed_lines(records: &[&Record]) -> String {
    let mut text = String::new();
    for record in records {
        text.push_str(&record_json(record).to_string());
        text.push('\n');
    }
    text
}

fn index(total: usize, mut partitions: Vec<Partition>) -> Result<String, String> {
    partitions.sort_by(|a, b| a.file.cmp(&b.file));
    let listed: Vec<Value> = partitions
        .iter()
        .map(|p| {
            let mut entry =
                json!({"file": p.file, "rows": p.rows, "sha256": p.sha256, "week": p.week});
            if let (Some((part, parts)), Some(object)) = (p.part, entry.as_object_mut()) {
                object.insert("part".to_string(), json!(part));
                object.insert("parts".to_string(), json!(parts));
            }
            if let (Some(counts), Some(object)) = (&p.counts, entry.as_object_mut()) {
                object.insert("counts".to_string(), counts.clone());
            }
            entry
        })
        .collect();
    pretty(&json!({
        "schema_version": crate::record::SCHEMA_VERSION,
        "count": total,
        "partitions": listed,
    }))
}

/// One record as the recent feed lists it: enough to find it, and nothing more.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RecentEntry {
    id: String,
    title: String,
    category: Vec<String>,
    date: Date,
    link: String,
}

impl RecentEntry {
    fn of(r: &Record) -> Self {
        RecentEntry {
            id: r.id.clone(),
            title: r.title.clone(),
            category: r.categories.clone(),
            date: r.date,
            link: format!("records/{}/{}.md", r.date.month_folder(), r.id),
        }
    }

    fn json(&self) -> Value {
        json!({
            "id": self.id,
            "title": self.title,
            "category": self.category,
            "date": self.date.to_string(),
            "link": self.link,
        })
    }
}

/// The records within [`RECENT_DAYS`] of the newest record, with only their id, title,
/// category, date and link.
fn recent(window: &VecDeque<RecentEntry>, newest: Option<Date>, issued: Option<Date>) -> String {
    // One record per line, so the file stays well inside the size limit. Pretty printing
    // would indent every category list and roughly double the size.
    let head = json!({
        "schema_version": crate::record::SCHEMA_VERSION,
        "licence": "CC-BY-4.0",
        "window_days": RECENT_DAYS,
        "newest": newest.map(|d| d.to_string()),
        "count": window.len(),
        "issued": issued.map(|d| d.to_string()),
    })
    .to_string();
    let items: Vec<String> = window.iter().map(|e| e.json().to_string()).collect();
    // The object without its closing brace, then the records array.
    let open = &head[..head.len() - 1];
    format!("{open},\"records\":[\n{}\n]}}\n", items.join(",\n"))
}

/// A value as indented JSON with a final newline, or the reason it cannot be written.
fn pretty<T: Serialize>(value: &T) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(value)
        .map_err(|e| format!("cannot write the generated JSON: {e}"))?;
    text.push('\n');
    Ok(text)
}

fn record_json(r: &Record) -> Value {
    let subjects: Vec<Value> = r
        .subjects
        .iter()
        .map(|s| {
            json!({
                "hub": s.hub,
                "repo": s.repo,
                "revision": s.revision,
                "files": s.files.iter().map(|f| json!({"sha256": f.sha256, "name": f.name})).collect::<Vec<_>>(),
            })
        })
        .collect();
    let affected: Vec<Value> = r
        .affected
        .iter()
        .map(|a| json!({"product": a.product, "versions": a.versions, "fixed": a.fixed, "ids": a.ids}))
        .collect();
    let sources: Vec<Value> = r
        .sources
        .iter()
        .map(|s| json!({"url": s.url, "publisher": s.publisher, "published": s.published.to_string(), "primary": s.primary}))
        .collect();
    json!({
        "id": r.id,
        "schema_version": r.schema_version,
        "kind": r.kind,
        "title": r.title,
        "date": r.date.to_string(),
        "date_precision": r.date_precision,
        "disclosed": r.disclosed.to_string(),
        "categories": r.categories,
        "layer": r.layer,
        "severity": r.severity,
        "confidence": r.confidence,
        "real_harm": r.real_harm,
        "poc": r.poc,
        "status": r.status,
        "status_checked": r.status_checked.to_string(),
        "disputed": r.disputed,
        "summary": r.summary(),
        "subjects": subjects,
        "affected": affected,
        "sources": sources,
        "indicators": r.indicators.as_ref().map(indicators_json),
    })
}

/// Every public indicator group, with the fields a record left out written as
/// empty. A record without an indicators table gives `null`.
fn indicators_json(i: &Indicators) -> Value {
    json!({
        "network": {
            "ip": i.network.ip,
            "domain": i.network.domain,
            "url": i.network.url,
            "port": i.network.port,
        },
        "file": {
            "sha256": i.file.sha256,
        },
    })
}

fn csv(records: &[&Record]) -> String {
    let mut out = String::from(CSV_HEADER);
    out.push('\n');
    for r in records {
        let subjects = r
            .subjects
            .iter()
            .map(|s| format!("{}:{}", s.hub, s.repo))
            .collect::<Vec<_>>()
            .join("; ");
        let sources = r
            .sources
            .iter()
            .map(|s| s.url.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        let cells = [
            r.id.clone(),
            r.kind.clone(),
            r.date.to_string(),
            r.title.clone(),
            r.categories.join("; "),
            r.layer.clone(),
            r.severity.clone(),
            r.confidence.clone(),
            r.real_harm.clone(),
            r.poc.to_string(),
            r.status.clone(),
            r.status_checked.to_string(),
            subjects,
            sources,
        ];
        let row: Vec<String> = cells.iter().map(|c| csv_cell(c)).collect();
        out.push_str(&row.join(","));
        out.push('\n');
    }
    out
}

/// Quotes a cell and neutralises a leading formula character, so a spreadsheet
/// shows the text instead of running it.
fn csv_cell(text: &str) -> String {
    let safe = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{text}")
    } else {
        text.to_string()
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

/// The source addresses, one per line, sorted and without repeats.
fn sources_text(urls: &BTreeSet<String>) -> String {
    let mut out = String::new();
    for url in urls {
        out.push_str(url);
        out.push('\n');
    }
    out
}

/// Replaces the text between the generated markers in the README.
fn readme_section(
    readme: &str,
    total: &Tally,
    newest: &[&Record],
    taxonomy: &Taxonomy,
    shown: &[&str],
) -> Result<String, String> {
    let start = readme
        .find(BEGIN_MARKER)
        .ok_or("README.md has no BEGIN:generated marker")?;
    let end = readme
        .find(END_MARKER)
        .ok_or("README.md has no END:generated marker")?;
    if end < start {
        return Err("README.md has its END:generated marker before its BEGIN marker".into());
    }
    let generated = generated_text(total, newest, taxonomy, shown);
    Ok(format!(
        "{}{BEGIN_MARKER}\n{generated}{}",
        &readme[..start],
        &readme[end..]
    ))
}

fn generated_text(
    total: &Tally,
    newest: &[&Record],
    taxonomy: &Taxonomy,
    shown: &[&str],
) -> String {
    let harm = total.by_real_harm.get("confirmed").copied().unwrap_or(0);
    let mut out = String::new();
    out.push_str("Generated by `mti build`. Do not edit this section by hand.\n\n");
    out.push_str(&format!(
        "**Records:** {}. **Proofs of concept:** {}. **Confirmed harm:** {harm}.\n\n",
        total.count, total.proofs
    ));
    if !shown.is_empty() {
        out.push_str("### Charts\n\n");
    }
    for (name, alt) in CHARTS.iter().filter(|(name, _)| shown.contains(name)) {
        out.push_str(&format!(
            "<picture>\n  <source media=\"(prefers-color-scheme: dark)\" srcset=\"dist/charts/{name}-dark.svg\">\n  <img alt=\"{alt}\" src=\"dist/charts/{name}-light.svg\">\n</picture>\n\n"
        ));
    }
    out.push_str("### Newest records\n\n");
    out.push_str("| Date | Record | Kind | Categories | Status |\n|---|---|---|---|---|\n");
    for r in newest.iter().rev() {
        let link = format!("records/{}/{}.md", r.date.month_folder(), r.id);
        out.push_str(&format!(
            "| {} | [{}]({}) | {} | {} | {} |\n",
            r.date,
            table_text(&r.title),
            link,
            r.kind,
            r.categories.join(", "),
            r.status
        ));
    }
    out.push_str("\n### Categories\n\n");
    out.push_str("| Id | Meaning | Layer | Automation | Severity | Records | Vendor names |\n|---|---|---|---|---|---|---|\n");
    for category in taxonomy.all() {
        let count = total.in_category.get(&category.id).copied().unwrap_or(0);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            category.id,
            table_text(&category.meaning),
            category.layer,
            category.automation,
            category.severity,
            count,
            vendor_text(category)
        ));
    }
    out.push('\n');
    out
}

/// The README charts, as `(file name, alt text)`, in the order the README shows them.
const CHARTS: [(&str, &str); 6] = [
    ("records-by-month", "Records by month"),
    ("categories", "Records by category"),
    ("reported-by-us", "Reported by Senbonzakura"),
    ("still-up", "Still up"),
    ("time-to-report", "Time to report"),
    ("withdrawn", "Withdrawn records"),
];

fn vendor_text(category: &crate::taxonomy::Category) -> String {
    let labels = [
        ("jfrog", "JFrog"),
        ("modelscan", "ModelScan"),
        ("protectai", "Protect AI"),
        ("others", "Others"),
    ];
    let mut parts = Vec::new();
    for (key, label) in labels {
        if let Some(names) = category.vendors.get(key) {
            if !names.is_empty() {
                parts.push(format!("{label}: {}", names.join(", ")));
            }
        }
    }
    if parts.is_empty() {
        "none listed".to_string()
    } else {
        table_text(&parts.join("; "))
    }
}

fn table_text(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// The folders that hold one file per month or per chart. Only generated files belong
/// in them, so a file the records no longer produce is removed.
const PARTITION_FOLDERS: [&str; 3] = ["dist/feed", "dist/csv", "dist/charts"];

/// Every generated file over [`MAX_GENERATED_BYTES`], with its size.
pub fn oversized(root: &Path, files: &BTreeMap<String, String>) -> Vec<Problem> {
    files
        .iter()
        .filter(|(_, text)| text.len() > MAX_GENERATED_BYTES)
        .map(|(relative, text)| {
            problem(
                &root.join(relative),
                &format!(
                    "is {} bytes, over the {MAX_GENERATED_BYTES} byte limit; split the records into smaller files",
                    text.len()
                ),
            )
        })
        .collect()
}

/// Reports every generated file that is missing or differs from the disk, every file over the
/// size limit, and every partition file the records no longer produce.
pub fn check(root: &Path, files: &BTreeMap<String, String>) -> Vec<Problem> {
    let mut problems = oversized(root, files);
    for (relative, expected) in files {
        let path = root.join(relative);
        match fs::read(&path) {
            Ok(bytes) => {
                if bytes != expected.as_bytes() {
                    problems.push(problem(&path, "is out of date; run mti build"));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                problems.push(problem(&path, "is missing; run mti build"));
            }
            Err(e) => problems.push(problem(&path, &format!("cannot be read: {e}"))),
        }
    }
    problems
}

fn problem(path: &Path, reason: &str) -> Problem {
    Problem {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}

/// Reports every partition file the records no longer produce. Only `mti build` owns the
/// partition folders, so this is checked by the build and not by `check`.
pub fn check_stale(root: &Path, files: &BTreeMap<String, String>) -> Vec<Problem> {
    match stale_paths(root, files) {
        Ok(stale) => stale
            .iter()
            .map(|path| problem(path, "is not produced by the records; run mti build"))
            .collect(),
        Err(found) => vec![found],
    }
}

/// Writes the whole archive's generated files: removes the partition files the records no
/// longer produce, then writes what changed. Returns how many files were written and removed.
pub fn write_archive(
    root: &Path,
    files: &BTreeMap<String, String>,
) -> Result<(usize, usize), String> {
    let removed = remove_stale(root, files)?;
    let written = write(root, files)?;
    Ok((written, removed))
}

/// Removes every partition file the records no longer produce, and returns how many.
pub fn remove_stale(root: &Path, files: &BTreeMap<String, String>) -> Result<usize, String> {
    let stale = stale_paths(root, files)
        .map_err(|found| format!("{}: {}", found.path.display(), found.reason))?;
    for path in &stale {
        fs::remove_file(path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
    }
    Ok(stale.len())
}

/// The files in the partition folders that `files` does not name.
fn stale_paths(root: &Path, files: &BTreeMap<String, String>) -> Result<Vec<PathBuf>, Problem> {
    stale_by(root, |name| files.contains_key(name))
}

/// The files in the partition folders that `is_expected` does not accept, given each one's
/// path relative to the root.
fn stale_by(root: &Path, is_expected: impl Fn(&str) -> bool) -> Result<Vec<PathBuf>, Problem> {
    let mut stale = Vec::new();
    for folder in PARTITION_FOLDERS {
        let dir = root.join(folder);
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(problem(&dir, &format!("cannot be listed: {e}"))),
        };
        for entry in entries {
            let entry = entry.map_err(|e| problem(&dir, &format!("cannot be listed: {e}")))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_expected(&format!("{folder}/{name}")) {
                stale.push(entry.path());
            }
        }
    }
    Ok(stale)
}

/// Writes every file that differs from the disk, through a temporary name, so a crash
/// never leaves a half written output in place. A file already holding the right bytes
/// is left alone, so an unchanged month is not rewritten. Returns how many files were written.
pub fn write(root: &Path, files: &BTreeMap<String, String>) -> Result<usize, String> {
    if let Some(found) = oversized(root, files).into_iter().next() {
        return Err(format!("{}: {}", found.path.display(), found.reason));
    }
    let mut written = 0;
    for (relative, content) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        match fs::read(&path) {
            Ok(bytes) if bytes == content.as_bytes() => continue,
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        }
        write_one(&path, content)?;
        written += 1;
    }
    Ok(written)
}

fn write_one(path: &Path, content: &str) -> Result<(), String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!("{name}.tmp"));
    fs::write(&tmp, content).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let cleanup = match fs::remove_file(&tmp) {
            Ok(()) => String::new(),
            Err(c) => format!(" (and could not remove {}: {c})", tmp.display()),
        };
        format!("cannot move {} into place: {e}{cleanup}", tmp.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn sample() -> Vec<Record> {
        let mut older = record::parse(GOOD).unwrap();
        older.id = "2026-11-20-older".into();
        older.date = Date::parse("2026-11-20").unwrap();
        older.disclosed = older.date;
        let newer = record::parse(GOOD).unwrap();
        vec![newer, older]
    }

    const README: &str =
        "# Title\n\nIntro.\n\n<!-- BEGIN:generated -->\nold\n<!-- END:generated -->\n\nFooter.\n";

    #[test]
    fn renders_every_file_in_a_fixed_order() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let keys: Vec<&String> = files.keys().collect();
        assert_eq!(
            keys,
            vec![
                "README.md",
                "dist/charts/categories-dark.svg",
                "dist/charts/categories-light.svg",
                "dist/charts/records-by-month-dark.svg",
                "dist/charts/records-by-month-light.svg",
                "dist/charts/still-up-dark.svg",
                "dist/charts/still-up-light.svg",
                "dist/csv/2026-W47.csv",
                "dist/csv/2026-W48.csv",
                "dist/feed-recent.json",
                "dist/feed/2026-W47.jsonl",
                "dist/feed/2026-W48.jsonl",
                "dist/index.json",
                "dist/sources.txt",
                "dist/stats.json",
                "docs/withdrawn.md"
            ]
        );
    }

    #[test]
    fn feed_partitions_carry_their_counts_and_csv_partitions_do_not() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let index: Value = serde_json::from_str(&files["dist/index.json"]).unwrap();
        let partitions = index["partitions"].as_array().unwrap();
        let find = |file: &str| partitions.iter().find(|p| p["file"] == file).unwrap();
        let feed = find("feed/2026-W48.jsonl");
        assert_eq!(feed["week"], "2026-W48");
        assert_eq!(feed["counts"]["categories"]["MT-EXEC-DESERIALISE"], 1);
        assert_eq!(feed["counts"]["status"]["unknown"], 1);
        assert_eq!(feed["counts"]["withdrawn"], 0);
        assert_eq!(feed["counts"]["months"]["2026-11"]["rows"], 1);
        assert!(find("csv/2026-W48.csv").get("counts").is_none());
    }

    #[test]
    fn a_first_party_disclosure_before_its_sighting_stops_the_build() {
        let mut records = sample();
        for source in &mut records[0].sources {
            source.publisher = crate::evidence::FIRST_PARTY.into();
        }
        records[0].first_seen = Some(crate::record::FirstSeen {
            day: Date::parse("2026-12-01").unwrap(),
            text: "2026-12-01T00:00:00Z".into(),
        });
        let err = render(&records, &taxonomy(), README).unwrap_err();
        assert!(
            err.contains("before its first_seen day 2026-12-01"),
            "{err}"
        );
    }

    #[test]
    fn the_readme_shows_each_chart_with_data_in_both_themes() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let readme = &files["README.md"];
        assert!(readme.contains("### Charts"));
        assert_eq!(readme.matches("<picture>").count(), 3);
        assert!(readme.contains("srcset=\"dist/charts/records-by-month-dark.svg\""));
        assert!(readme.contains("src=\"dist/charts/still-up-light.svg\""));
        for absent in ["reported-by-us", "time-to-report", "withdrawn"] {
            assert!(!readme.contains(absent), "{absent}");
        }
    }

    /// The sample with a first sighting and a withdrawal, so every chart has a value.
    fn sample_with_every_chart() -> Vec<Record> {
        let mut records = sample();
        for source in &mut records[0].sources {
            source.publisher = crate::evidence::FIRST_PARTY.into();
        }
        records[0].first_seen = Some(crate::record::FirstSeen {
            day: Date::parse("2026-11-27").unwrap(),
            text: "2026-11-27T00:00:00Z".into(),
        });
        records[1].withdrawn = true;
        records[1].withdrawn_on = Some(Date::parse("2026-12-01").unwrap());
        records
    }

    #[test]
    fn a_chart_appears_once_it_has_data() {
        let files = render(&sample_with_every_chart(), &taxonomy(), README).unwrap();
        assert_eq!(files["README.md"].matches("<picture>").count(), 6);
        for name in ["reported-by-us", "time-to-report", "withdrawn"] {
            assert!(files.contains_key(&format!("dist/charts/{name}-light.svg")));
            assert!(files["README.md"].contains(&format!("dist/charts/{name}-dark.svg")));
        }
    }

    #[test]
    fn a_chart_that_loses_its_data_is_removed() {
        let dir = std::env::temp_dir().join("mti-build-chart-stale");
        let _ = fs::remove_dir_all(&dir);
        let full = render(&sample_with_every_chart(), &taxonomy(), README).unwrap();
        write_archive(&dir, &full).unwrap();
        let fewer = render(&sample(), &taxonomy(), README).unwrap();
        assert_eq!(check_stale(&dir, &fewer).len(), 6);
        assert_eq!(write_archive(&dir, &fewer).unwrap().1, 6);
        assert!(!dir.join("dist/charts/withdrawn-light.svg").exists());
        assert!(check_stale(&dir, &fewer).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn json_that_cannot_be_written_is_an_error_with_its_reason() {
        let unwritable = BTreeMap::from([(vec![1u8], 1u8)]);
        let error = pretty(&unwritable).unwrap_err();
        assert!(
            error.starts_with("cannot write the generated JSON: "),
            "{error}"
        );
        assert!(error.contains("key must be a string"), "{error}");
        assert_eq!(pretty(&[1u8]).unwrap(), "[\n  1\n]\n");
    }

    #[test]
    fn an_empty_archive_has_no_charts_heading() {
        let files = render(&[], &taxonomy(), README).unwrap();
        assert!(!files["README.md"].contains("### Charts"));
        assert!(!files.keys().any(|path| path.starts_with("dist/charts/")));
    }

    #[test]
    fn a_hand_edited_chart_fails_the_check() {
        let dir = std::env::temp_dir().join("mti-build-chart-check");
        let _ = fs::remove_dir_all(&dir);
        let files = render(&sample(), &taxonomy(), README).unwrap();
        write(&dir, &files).unwrap();
        assert!(check(&dir, &files).is_empty());
        let chart = dir.join("dist/charts/still-up-dark.svg");
        fs::write(&chart, "<svg/>\n").unwrap();
        let problems = check(&dir, &files);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].path.ends_with("still-up-dark.svg"));
        assert!(problems[0].reason.contains("out of date"));
    }

    #[test]
    fn withdrawn_page_says_so_when_nothing_is_withdrawn() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert!(files["docs/withdrawn.md"].starts_with("# Withdrawn records\n"));
        assert!(files["docs/withdrawn.md"].contains("No records have been withdrawn."));
    }

    #[test]
    fn withdrawn_page_lists_withdrawn_records_newest_first() {
        let mut older = record::parse(GOOD).unwrap();
        older.id = "2026-11-20-older".into();
        older.date = Date::parse("2026-11-20").unwrap();
        older.withdrawn = true;
        older.withdrawn_on = Some(Date::parse("2026-12-01").unwrap());
        let mut newer = record::parse(GOOD).unwrap();
        newer.withdrawn = true;
        newer.withdrawn_on = Some(Date::parse("2026-12-02").unwrap());
        let mut kept = record::parse(GOOD).unwrap();
        kept.id = "2026-11-19-kept".into();
        kept.date = Date::parse("2026-11-19").unwrap();
        let files = render(&[older, newer, kept], &taxonomy(), README).unwrap();
        let page = &files["docs/withdrawn.md"];
        assert!(!page.contains("No records have been withdrawn."));
        assert!(!page.contains("2026-11-19-kept"));
        let newer_row = page.find(
            "| [An example](../records/2026-11/2026-11-27-example.md) | 2026-11-27 | 2026-12-02 |",
        );
        let older_row = page.find(
            "| [An example](../records/2026-11/2026-11-20-older.md) | 2026-11-20 | 2026-12-01 |",
        );
        assert!(newer_row.is_some() && older_row.is_some());
        assert!(newer_row < older_row);
    }

    #[test]
    fn a_withdrawn_record_without_a_date_is_refused() {
        let mut broken = record::parse(GOOD).unwrap();
        broken.withdrawn = true;
        let error = render(&[broken], &taxonomy(), README).unwrap_err();
        assert!(error.contains("2026-11-27-example"));
        assert!(error.contains("withdrawn_on"));
    }

    #[test]
    fn output_does_not_depend_on_input_order() {
        let mut reversed = sample();
        reversed.reverse();
        let a = render(&sample(), &taxonomy(), README).unwrap();
        let b = render(&reversed, &taxonomy(), README).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn feed_lists_records_and_the_vendor_names() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let feed: Value = serde_json::from_str(&files["dist/feed-recent.json"]).unwrap();
        assert_eq!(feed["count"], 2);
        assert_eq!(feed["licence"], "CC-BY-4.0");
        assert_eq!(feed["issued"], "2026-11-27");
        assert_eq!(feed["records"][0]["id"], "2026-11-20-older");
        let entry = feed["records"][0].as_object().unwrap();
        let keys: Vec<&str> = entry.keys().map(String::as_str).collect();
        assert_eq!(keys, ["category", "date", "id", "link", "title"]);
        assert_eq!(
            feed["records"][0]["link"],
            "records/2026-11/2026-11-20-older.md"
        );
        assert!(feed.get("categories").is_none());
    }

    #[test]
    fn feed_exports_indicators_and_the_schema_version() {
        let mut records = sample();
        records[0].schema_version = 2;
        records[0].indicators = Some(crate::indicators::Indicators {
            network: crate::indicators::Network {
                ip: vec!["203.0.113[.]7".into()],
                port: vec![443],
                ..Default::default()
            },
            ..Default::default()
        });
        let files = render(&records, &taxonomy(), README).unwrap();
        let recent: Value = serde_json::from_str(&files["dist/feed-recent.json"]).unwrap();
        assert_eq!(recent["schema_version"], 4);
        let lines: Vec<Value> = ["dist/feed/2026-W47.jsonl", "dist/feed/2026-W48.jsonl"]
            .iter()
            .flat_map(|file| files[*file].lines())
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let with = &lines[1];
        assert_eq!(with["schema_version"], 2);
        assert_eq!(with["indicators"]["network"]["ip"][0], "203.0.113[.]7");
        assert_eq!(with["indicators"]["network"]["port"][0], 443);
        assert_eq!(with["indicators"]["file"]["sha256"], json!([]));
        assert!(with["indicators"].get("account").is_none());
        assert_eq!(lines[0]["schema_version"], 1);
        assert!(lines[0]["indicators"].is_null());
    }

    #[test]
    fn an_empty_archive_has_no_issue_date() {
        let files = render(&[], &taxonomy(), README).unwrap();
        let recent: Value = serde_json::from_str(&files["dist/feed-recent.json"]).unwrap();
        assert_eq!(recent["count"], 0);
        assert!(recent["issued"].is_null());
        assert!(recent["newest"].is_null());
        let index: Value = serde_json::from_str(&files["dist/index.json"]).unwrap();
        assert_eq!(index["partitions"], json!([]));
        assert_eq!(files["dist/sources.txt"], "");
    }

    #[test]
    fn stats_count_each_axis() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let stats: Value = serde_json::from_str(&files["dist/stats.json"]).unwrap();
        assert_eq!(stats["count"], 2);
        assert_eq!(stats["proofs_of_concept"], 2);
        assert_eq!(stats["by_kind"]["malicious-model"], 2);
        assert_eq!(stats["by_month"]["2026-11"], 2);
        assert_eq!(stats["by_category"]["MT-EXEC-DESERIALISE"], 2);
    }

    #[test]
    fn csv_quotes_cells_and_neutralises_formulas() {
        assert_eq!(csv_cell("plain"), "\"plain\"");
        assert_eq!(csv_cell("a \"quote\""), "\"a \"\"quote\"\"\"");
        assert_eq!(csv_cell("=HYPERLINK(x)"), "\"'=HYPERLINK(x)\"");
        assert_eq!(csv_cell("+1"), "\"'+1\"");
        assert_eq!(csv_cell("-1"), "\"'-1\"");
        assert_eq!(csv_cell("@x"), "\"'@x\"");
        assert_eq!(csv_cell("\tx"), "\"'\tx\"");
        assert_eq!(csv_cell("\rx"), "\"'\rx\"");
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert!(files["dist/csv/2026-W48.csv"].starts_with(CSV_HEADER));
        assert_eq!(files["dist/csv/2026-W48.csv"].lines().count(), 2);
    }

    #[test]
    fn sources_are_unique_and_sorted() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert_eq!(files["dist/sources.txt"], "https://example.org/report\n");
    }

    #[test]
    fn the_readme_section_is_replaced_and_the_rest_kept() {
        let files = render(&sample(), &taxonomy(), README).unwrap();
        let readme = &files["README.md"];
        assert!(readme.starts_with("# Title\n\nIntro.\n\n<!-- BEGIN:generated -->\n"));
        assert!(readme.contains("**Records:** 2."));
        assert!(
            readme.contains("| 2026-11-27 | [An example](records/2026-11/2026-11-27-example.md)")
        );
        assert!(readme.contains("MT-EXEC-DESERIALISE"));
        assert!(readme.ends_with("<!-- END:generated -->\n\nFooter.\n"));
        assert!(!readme.contains("\nold\n"));
    }

    #[test]
    fn a_readme_without_markers_is_refused() {
        assert!(render(&[], &taxonomy(), "no markers")
            .unwrap_err()
            .contains("BEGIN"));
        let no_end = "<!-- BEGIN:generated -->\n";
        assert!(render(&[], &taxonomy(), no_end)
            .unwrap_err()
            .contains("END"));
        let reversed = "<!-- END:generated -->\n<!-- BEGIN:generated -->\n";
        assert!(render(&[], &taxonomy(), reversed)
            .unwrap_err()
            .contains("before its BEGIN"));
    }

    #[test]
    fn table_text_escapes_pipes_and_newlines() {
        assert_eq!(table_text("a|b\nc"), "a\\|b c");
    }

    #[test]
    fn a_category_with_no_vendor_names_says_so() {
        let mut category = taxonomy().get("MT-LOADER-CODE").unwrap().clone();
        category.vendors.clear();
        assert_eq!(vendor_text(&category), "none listed");
        let mut empty_lists = taxonomy().get("MT-LOADER-CODE").unwrap().clone();
        empty_lists.vendors.insert("jfrog".into(), vec![]);
        assert_eq!(vendor_text(&empty_lists), "none listed");
    }

    #[test]
    fn check_reports_missing_and_stale_files() {
        let dir = std::env::temp_dir().join("mti-build-check-unit");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut files = BTreeMap::new();
        files.insert("a.txt".to_string(), "new\n".to_string());
        let missing = check(&dir, &files);
        assert!(missing[0].reason.contains("missing"));
        fs::write(dir.join("a.txt"), "old\n").unwrap();
        assert!(check(&dir, &files)[0].reason.contains("out of date"));
        fs::write(dir.join("a.txt"), "new\n").unwrap();
        assert!(check(&dir, &files).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn check_reports_an_unreadable_path() {
        let dir = std::env::temp_dir().join("mti-build-check-unreadable");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a.txt")).unwrap();
        let mut files = BTreeMap::new();
        files.insert("a.txt".to_string(), "x".to_string());
        assert!(check(&dir, &files)[0].reason.contains("cannot be read"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_creates_folders_and_leaves_no_temporary_file() {
        let dir = std::env::temp_dir().join("mti-build-write-unit");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let files = render(&sample(), &taxonomy(), README).unwrap();
        assert_eq!(write(&dir, &files).unwrap(), 16);
        assert!(check(&dir, &files).is_empty());
        assert!(!dir.join("dist/index.json.tmp").exists());
        assert_eq!(write(&dir, &files).unwrap(), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_reports_a_failed_rename_and_the_temporary_name() {
        let dir = std::env::temp_dir().join("mti-build-write-fail");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("target")).unwrap();
        let err = write_one(&dir.join("target"), "x").unwrap_err();
        assert!(err.contains("cannot move"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_reports_a_folder_that_cannot_be_created() {
        let dir = std::env::temp_dir().join("mti-build-write-blocked");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("dist"), "a file, not a folder").unwrap();
        let mut files = BTreeMap::new();
        files.insert("dist/x.json".to_string(), "{}".to_string());
        assert!(write(&dir, &files).unwrap_err().contains("cannot create"));
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// Tests for the monthly partitions, the recent feed, and the removal of stale partition files.
#[cfg(test)]
mod partition_tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    const README: &str = "# Title\n\n<!-- BEGIN:generated -->\n<!-- END:generated -->\n";

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn dated(id: &str, date: &str) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.date = Date::parse(date).unwrap();
        record.disclosed = record.date;
        record
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-partition-{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn sha256_matches_the_published_test_vector() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn each_week_has_its_own_partitions_and_the_index_lists_them_in_order() {
        let records = vec![
            dated("2026-10-05-a", "2026-10-05"),
            dated("2026-11-27-b", "2026-11-27"),
        ];
        let files = render(&records, &taxonomy(), README).unwrap();
        assert_eq!(files["dist/feed/2026-W41.jsonl"].lines().count(), 1);
        assert_eq!(files["dist/csv/2026-W41.csv"].lines().count(), 2);
        assert!(files["dist/feed/2026-W41.jsonl"].contains("\"id\":\"2026-10-05-a\""));
        let index: Value = serde_json::from_str(&files["dist/index.json"]).unwrap();
        assert_eq!(index["count"], 2);
        let listed: Vec<&str> = index["partitions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["file"].as_str().unwrap())
            .collect();
        assert_eq!(
            listed,
            [
                "csv/2026-W41.csv",
                "csv/2026-W48.csv",
                "feed/2026-W41.jsonl",
                "feed/2026-W48.jsonl"
            ]
        );
        let feed_week_41 = &index["partitions"][2];
        assert_eq!(feed_week_41["week"], "2026-W41");
        assert_eq!(feed_week_41["rows"], 1);
        assert_eq!(
            feed_week_41["sha256"],
            sha256_hex(&files["dist/feed/2026-W41.jsonl"]).as_str()
        );
        assert!(feed_week_41.get("part").is_none());
    }

    #[test]
    fn a_week_that_straddles_a_month_end_is_one_partition_with_both_months_counted() {
        let records = vec![
            dated("2026-10-31-a", "2026-10-31"),
            dated("2026-11-01-b", "2026-11-01"),
        ];
        let files = render(&records, &taxonomy(), README).unwrap();
        assert_eq!(files["dist/feed/2026-W44.jsonl"].lines().count(), 2);
        let index: Value = serde_json::from_str(&files["dist/index.json"]).unwrap();
        let feed = &index["partitions"][1];
        assert_eq!(feed["file"], "feed/2026-W44.jsonl");
        assert_eq!(feed["rows"], 2);
        assert_eq!(feed["counts"]["months"]["2026-10"]["rows"], 1);
        assert_eq!(feed["counts"]["months"]["2026-11"]["rows"], 1);
        let svg = &files["dist/charts/records-by-month-light.svg"];
        assert!(
            svg.contains(">2026-10<") && svg.contains(">2026-11<"),
            "{svg}"
        );
    }

    #[test]
    fn the_recent_feed_holds_the_ninety_days_up_to_the_newest_record() {
        let records = vec![
            dated("2026-08-29-before", "2026-08-29"),
            dated("2026-08-30-edge", "2026-08-30"),
            dated("2026-11-27-newest", "2026-11-27"),
        ];
        let files = render(&records, &taxonomy(), README).unwrap();
        let recent: Value = serde_json::from_str(&files["dist/feed-recent.json"]).unwrap();
        assert_eq!(recent["window_days"], RECENT_DAYS);
        assert_eq!(recent["newest"], "2026-11-27");
        assert_eq!(recent["count"], 2);
        assert_eq!(recent["records"][0]["id"], "2026-08-30-edge");
    }

    #[test]
    fn a_partition_no_record_produces_is_reported_and_removed() {
        let dir = scratch("stale");
        let files = render(&[dated("2026-11-27-a", "2026-11-27")], &taxonomy(), README).unwrap();
        write(&dir, &files).unwrap();
        fs::write(dir.join("dist/feed/2030-01.jsonl"), "stray\n").unwrap();
        let stale = check_stale(&dir, &files);
        assert_eq!(stale.len(), 1);
        assert!(stale[0].path.ends_with("2030-01.jsonl"));
        assert!(stale[0].reason.contains("not produced by the records"));
        assert_eq!(remove_stale(&dir, &files).unwrap(), 1);
        assert!(check_stale(&dir, &files).is_empty());
        assert!(!dir.join("dist/feed/2030-01.jsonl").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_archive_counts_what_it_wrote_and_what_it_removed() {
        let dir = scratch("archive");
        let files = render(&[dated("2026-11-27-a", "2026-11-27")], &taxonomy(), README).unwrap();
        assert_eq!(write_archive(&dir, &files).unwrap(), (14, 0));
        assert_eq!(write_archive(&dir, &files).unwrap(), (0, 0));
        fs::write(dir.join("dist/csv/2030-01.csv"), "stray\n").unwrap();
        assert_eq!(write_archive(&dir, &files).unwrap(), (0, 1));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_partition_folder_that_is_a_file_is_reported_not_skipped() {
        let dir = scratch("folder-is-file");
        fs::create_dir_all(dir.join("dist")).unwrap();
        fs::write(dir.join("dist/feed"), "not a folder").unwrap();
        let files = BTreeMap::new();
        let problems = check_stale(&dir, &files);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].reason.contains("cannot be listed"));
        assert!(remove_stale(&dir, &files)
            .unwrap_err()
            .contains("cannot be listed"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_stale_entry_that_cannot_be_removed_is_an_error() {
        let dir = scratch("stale-dir");
        fs::create_dir_all(dir.join("dist/feed/stray.jsonl")).unwrap();
        let reason = remove_stale(&dir, &BTreeMap::new()).unwrap_err();
        assert!(reason.starts_with("cannot remove "), "{reason}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_generated_file_that_cannot_be_read_stops_the_write() {
        let dir = scratch("unreadable");
        fs::create_dir_all(dir.join("dist/feed/2026-11.jsonl")).unwrap();
        let mut files = BTreeMap::new();
        files.insert("dist/feed/2026-11.jsonl".to_string(), "x\n".to_string());
        let reason = write(&dir, &files).unwrap_err();
        assert!(reason.starts_with("cannot read "), "{reason}");
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[cfg(test)]
mod size_tests {
    use super::*;

    #[test]
    fn a_file_over_the_limit_is_refused_by_the_check_and_the_write() {
        let dir = std::env::temp_dir().join(format!("mti-size-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut files = BTreeMap::new();
        files.insert(
            "dist/feed/2026-11.jsonl".to_string(),
            "x".repeat(MAX_GENERATED_BYTES + 1),
        );
        files.insert("dist/stats.json".to_string(), "{}\n".to_string());
        let problems = oversized(&dir, &files);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].path.ends_with("2026-11.jsonl"));
        assert!(problems[0].reason.contains("over the 10000000 byte limit"));
        assert!(check(&dir, &files)
            .iter()
            .any(|p| p.reason.contains("over the 10000000 byte limit")));
        let reason = write(&dir, &files).unwrap_err();
        assert!(reason.contains("over the 10000000 byte limit"), "{reason}");
        assert!(!dir.join("dist/stats.json").exists(), "nothing is written");
    }

    #[test]
    fn a_file_at_the_limit_is_accepted() {
        let dir = std::env::temp_dir().join(format!("mti-size-ok-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut files = BTreeMap::new();
        files.insert(
            "dist/feed/2026-11.jsonl".to_string(),
            "x".repeat(MAX_GENERATED_BYTES),
        );
        assert!(oversized(&dir, &files).is_empty());
        assert_eq!(write(&dir, &files).unwrap(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}

/// Every file under the staging folder, by its path relative to it, with `/` separators.
fn staged_names(staging: &Path) -> Result<BTreeSet<String>, String> {
    let mut names = BTreeSet::new();
    let mut pending = vec![staging.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries =
            fs::read_dir(&dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
            let path = entry.path();
            let kind = entry
                .file_type()
                .map_err(|e| format!("cannot read the type of {}: {e}", path.display()))?;
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            let relative = path
                .strip_prefix(staging)
                .map_err(|e| format!("{} is not in {}: {e}", path.display(), staging.display()))?;
            names.insert(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(names)
}

/// Compares the staged generated files with the archive, and reports the partition files the
/// staged set no longer produces. Returns how many files were staged, and the problems.
pub fn check_staged(root: &Path, staging: &Path) -> Result<(usize, Vec<Problem>), String> {
    let names = staged_names(staging)?;
    let mut problems = Vec::new();
    for name in &names {
        let staged = staging.join(name);
        let expected =
            fs::read(&staged).map_err(|e| format!("cannot read {}: {e}", staged.display()))?;
        let path = root.join(name);
        match fs::read(&path) {
            Ok(bytes) if bytes == expected => {}
            Ok(_) => problems.push(problem(&path, "is out of date; run mti build")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                problems.push(problem(&path, "is missing; run mti build"));
            }
            Err(e) => problems.push(problem(&path, &format!("cannot be read: {e}"))),
        }
    }
    match stale_by(root, |name| names.contains(name)) {
        Ok(stale) => {
            for path in stale {
                problems.push(problem(
                    &path,
                    "is not produced by the records; run mti build",
                ));
            }
        }
        Err(found) => problems.push(found),
    }
    Ok((names.len(), problems))
}

/// Moves the staged files into the archive, leaving alone any file already holding the same
/// bytes, removes the partition files the staged set no longer produces, and removes the
/// staging folder. Returns how many files were written and how many were removed.
pub fn install(root: &Path, staging: &Path) -> Result<(usize, usize), String> {
    let names = staged_names(staging)?;
    let stale = stale_by(root, |name| names.contains(name))
        .map_err(|found| format!("{}: {}", found.path.display(), found.reason))?;
    for path in &stale {
        fs::remove_file(path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
    }
    let mut written = 0;
    for name in &names {
        let staged = staging.join(name);
        let content =
            fs::read(&staged).map_err(|e| format!("cannot read {}: {e}", staged.display()))?;
        let dest = root.join(name);
        match fs::read(&dest) {
            Ok(bytes) if bytes == content => continue,
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot read {}: {e}", dest.display())),
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        fs::rename(&staged, &dest)
            .map_err(|e| format!("cannot move {} into place: {e}", dest.display()))?;
        written += 1;
    }
    fs::remove_dir_all(staging).map_err(|e| format!("cannot remove {}: {e}", staging.display()))?;
    Ok((written, stale.len()))
}

#[cfg(test)]
mod staging_tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    const README: &str = "# Title\n\n<!-- BEGIN:generated -->\n<!-- END:generated -->\n";

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn dated(id: &str, date: &str) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.date = Date::parse(date).unwrap();
        record.disclosed = record.date;
        record
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mti-staging-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn the_generator_refuses_a_record_out_of_date_order() {
        let taxonomy = taxonomy();
        let mut sink = MemorySink::default();
        let mut generator = Generator::new(&taxonomy, README, &mut sink);
        generator.push(dated("2026-11-20-b", "2026-11-20")).unwrap();
        let reason = generator
            .push(dated("2026-11-19-a", "2026-11-19"))
            .unwrap_err();
        assert!(reason.contains("date and id order"), "{reason}");
    }

    #[test]
    fn the_generator_refuses_a_record_out_of_id_order_on_the_same_day() {
        let taxonomy = taxonomy();
        let mut sink = MemorySink::default();
        let mut generator = Generator::new(&taxonomy, README, &mut sink);
        generator.push(dated("2026-11-20-b", "2026-11-20")).unwrap();
        let reason = generator
            .push(dated("2026-11-20-a", "2026-11-20"))
            .unwrap_err();
        assert!(reason.contains("2026-11-20-a"), "{reason}");
    }

    #[test]
    fn a_dir_sink_refuses_a_file_over_the_limit() {
        let dir = scratch("sink");
        let mut sink = DirSink::new(dir.clone());
        let reason = sink
            .emit(
                "dist/feed/2026-11.jsonl",
                "x".repeat(MAX_GENERATED_BYTES + 1),
            )
            .unwrap_err();
        assert!(reason.contains("over the 10000000 byte limit"), "{reason}");
        assert!(!dir.join("dist/feed/2026-11.jsonl").exists());
        sink.emit("dist/stats.json", "{}\n".into()).unwrap();
        assert!(dir.join("dist/stats.json").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_dir_sink_reports_a_folder_it_cannot_create() {
        let dir = scratch("sink-blocked");
        put(&dir, "dist", "not a folder");
        let mut sink = DirSink::new(dir.clone());
        let reason = sink.emit("dist/stats.json", "{}\n".into()).unwrap_err();
        assert!(reason.contains("cannot create"), "{reason}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_archive_is_an_error_when_streamed() {
        let dir = scratch("missing-archive");
        let missing = dir.join("no-such-archive");
        let mut sink = MemorySink::default();
        let reason = stream_archive(&missing, &taxonomy(), README, &mut sink).unwrap_err();
        assert!(!reason.is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    fn text_for(id: &str, date: &str) -> String {
        GOOD.replace("2026-11-27-example", id)
            .replace("2026-11-27", date)
    }

    fn write_record(root: &Path, id: &str, date: &str) {
        put(
            root,
            &format!("records/{}/{id}.md", &date[..7]),
            &text_for(id, date),
        );
    }

    #[test]
    fn a_streamed_archive_renders_the_same_files_as_the_records() {
        let root = scratch("streamed");
        write_record(&root, "2026-11-20-b", "2026-11-20");
        write_record(&root, "2026-11-27-a", "2026-11-27");
        write_record(&root, "2026-10-02-c", "2026-10-02");
        let taxonomy = taxonomy();
        let mut sink = MemorySink::default();
        let streamed = stream_archive(&root, &taxonomy, README, &mut sink).unwrap();
        assert_eq!(streamed.count, 3);
        assert!(streamed.problems.is_empty(), "{:?}", streamed.problems);
        let sorted = vec![
            record::parse(&text_for("2026-10-02-c", "2026-10-02")).unwrap(),
            record::parse(&text_for("2026-11-20-b", "2026-11-20")).unwrap(),
            record::parse(&text_for("2026-11-27-a", "2026-11-27")).unwrap(),
        ];
        let rendered = render(&sorted, &taxonomy, README).unwrap();
        assert_eq!(sink.0, rendered);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_streamed_archive_with_a_broken_record_returns_its_problems() {
        let root = scratch("streamed-bad");
        write_record(&root, "2026-11-20-b", "2026-11-20");
        put(&root, "records/2026-11/2026-11-21-bad.md", "not a record\n");
        let mut sink = MemorySink::default();
        let streamed = stream_archive(&root, &taxonomy(), README, &mut sink).unwrap();
        assert!(!streamed.problems.is_empty());
        assert!(sink.0.is_empty(), "nothing is emitted for a broken archive");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_failed_staged_name_listing_is_an_error() {
        let dir = scratch("listing");
        let reason = staged_names(&dir.join("absent")).unwrap_err();
        assert!(reason.contains("cannot list"), "{reason}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn install_moves_changed_files_and_removes_stale_ones() {
        let root = scratch("install");
        let staging = root.join(".mti-staging");
        put(&root, "dist/feed/2026-11.jsonl", "old\n");
        put(&root, "dist/feed/2026-10.jsonl", "gone\n");
        put(&root, "dist/csv/2026-11.csv", "same\n");
        put(&staging, "dist/feed/2026-11.jsonl", "new\n");
        put(&staging, "dist/csv/2026-11.csv", "same\n");
        put(&staging, "dist/stats.json", "{}\n");
        assert_eq!(install(&root, &staging).unwrap(), (2, 1));
        assert_eq!(
            fs::read_to_string(root.join("dist/feed/2026-11.jsonl")).unwrap(),
            "new\n"
        );
        assert_eq!(
            fs::read_to_string(root.join("dist/stats.json")).unwrap(),
            "{}\n"
        );
        assert!(!root.join("dist/feed/2026-10.jsonl").exists());
        assert!(!staging.exists(), "the staging folder is removed");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn install_refuses_a_destination_it_cannot_read() {
        let root = scratch("install-blocked");
        let staging = root.join(".mti-staging");
        fs::create_dir_all(root.join("dist/stats.json")).unwrap();
        put(&staging, "dist/stats.json", "{}\n");
        let reason = install(&root, &staging).unwrap_err();
        assert!(reason.contains("cannot read"), "{reason}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn check_staged_reports_out_of_date_missing_unreadable_and_stale_files() {
        let root = scratch("check");
        let staging = root.join(".mti-staging");
        put(&root, "dist/feed/2026-11.jsonl", "old\n");
        put(&root, "dist/feed/2026-10.jsonl", "gone\n");
        fs::create_dir_all(root.join("dist/csv/2026-11.csv")).unwrap();
        put(&staging, "dist/feed/2026-11.jsonl", "new\n");
        put(&staging, "dist/csv/2026-11.csv", "csv\n");
        put(&staging, "dist/stats.json", "{}\n");
        let (files, problems) = check_staged(&root, &staging).unwrap();
        assert_eq!(files, 3);
        let reasons: Vec<&str> = problems.iter().map(|p| p.reason.as_str()).collect();
        assert!(
            reasons.iter().any(|r| r.contains("out of date")),
            "{reasons:?}"
        );
        assert!(reasons.iter().any(|r| r.contains("missing")), "{reasons:?}");
        assert!(
            reasons.iter().any(|r| r.contains("cannot be read")),
            "{reasons:?}"
        );
        assert!(
            reasons.iter().any(|r| r.contains("not produced")),
            "{reasons:?}"
        );
        assert_eq!(problems.len(), 4);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn check_staged_passes_when_the_archive_matches() {
        let root = scratch("check-ok");
        let staging = root.join(".mti-staging");
        put(&root, "dist/stats.json", "{}\n");
        put(&staging, "dist/stats.json", "{}\n");
        assert_eq!(check_staged(&root, &staging).unwrap(), (1, Vec::new()));
        fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    fn dated(id: &str, date: &str, category: &str) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.date = Date::parse(date).unwrap();
        record.disclosed = record.date;
        record.categories = vec![category.into(), category.into()];
        record.poc = id.contains('b');
        record
    }

    #[test]
    fn merged_month_tallies_give_the_same_stats_as_one_pass() {
        let records = [
            dated("2026-10-02-a", "2026-10-02", "MT-EXEC-DESERIALISE"),
            dated("2026-10-09-bb", "2026-10-09", "MT-EXEC-DESERIALISE"),
            dated("2026-11-01-c", "2026-11-01", "MT-EXEC-DESERIALISE"),
        ];
        let mut one_pass = Tally::default();
        for record in &records {
            one_pass.add(record);
        }
        let mut merged = Tally::default();
        for month in [&records[..2], &records[2..]] {
            let mut tally = Tally::default();
            for record in month {
                tally.add(record);
            }
            merged.merge(tally);
        }
        assert_eq!(merged.stats_json(), one_pass.stats_json());
        assert_eq!(merged.count, 3);
        assert_eq!(merged.issued, one_pass.issued);
    }

    #[test]
    fn merging_an_empty_tally_changes_nothing() {
        let mut tally = Tally::default();
        tally.add(&dated("2026-10-02-a", "2026-10-02", "MT-EXEC-DESERIALISE"));
        let before = tally.stats_json();
        tally.merge(Tally::default());
        assert_eq!(tally.stats_json(), before);
    }
}

#[cfg(test)]
mod part_tests {
    use super::*;
    use crate::date::Date;
    use crate::record::{self, tests::GOOD};

    const README: &str = "# Title\n\n<!-- BEGIN:generated -->\n<!-- END:generated -->\n";

    fn taxonomy() -> Taxonomy {
        Taxonomy::parse(include_str!("../taxonomy/categories.toml")).unwrap()
    }

    fn dated(id: &str, date: &str) -> Record {
        let mut record = record::parse(GOOD).unwrap();
        record.id = id.into();
        record.date = Date::parse(date).unwrap();
        record.disclosed = record.date;
        record
    }

    /// The smallest limit that holds two of these records in one part, but not three.
    fn two_per_part(first: &Record) -> usize {
        let head = csv(&[]).len();
        let feed_one = feed_lines(&[first]).len();
        let csv_row = csv(&[first]).len() - head;
        (2 * feed_one).max(head + 2 * csv_row) + 1
    }

    #[test]
    fn a_week_over_the_limit_splits_into_numbered_parts_in_order() {
        let records = vec![
            dated("2026-10-05-a", "2026-10-05"),
            dated("2026-10-06-b", "2026-10-06"),
            dated("2026-10-07-c", "2026-10-07"),
        ];
        let limit = two_per_part(&records[0]);
        let taxonomy = taxonomy();
        let mut sink = MemorySink::default();
        let mut generator = Generator::new(&taxonomy, README, &mut sink).with_limit(limit);
        for record in records.clone() {
            generator.push(record).unwrap();
        }
        generator.finish().unwrap();
        let files = sink.0;
        assert!(
            !files.contains_key("dist/feed/2026-W41.jsonl"),
            "no unnumbered file"
        );
        let first = &files["dist/feed/2026-W41-1.jsonl"];
        let second = &files["dist/feed/2026-W41-2.jsonl"];
        assert_eq!(first.lines().count(), 2);
        assert_eq!(second.lines().count(), 1);
        assert!(second.contains("\"id\":\"2026-10-07-c\""));
        assert!(files["dist/csv/2026-W41-2.csv"].starts_with(CSV_HEADER));
        let index: Value = serde_json::from_str(&files["dist/index.json"]).unwrap();
        let parts: Vec<&Value> = index["partitions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| {
                p["file"] == "feed/2026-W41-1.jsonl" || p["file"] == "feed/2026-W41-2.jsonl"
            })
            .collect();
        assert_eq!(parts.len(), 2);
        assert_eq!(
            (parts[0]["part"].as_u64(), parts[0]["parts"].as_u64()),
            (Some(1), Some(2))
        );
        assert_eq!(
            (parts[1]["part"].as_u64(), parts[1]["parts"].as_u64()),
            (Some(2), Some(2))
        );
        assert_eq!(parts[0]["week"], "2026-W41");
        assert_eq!(parts[0]["rows"], 2);
        assert_eq!(parts[0]["counts"]["months"]["2026-10"]["rows"], 2);
        assert_eq!(
            parts[1]["sha256"],
            sha256_hex(&files["dist/feed/2026-W41-2.jsonl"]).as_str()
        );
    }

    #[test]
    fn a_record_that_alone_passes_the_limit_is_refused() {
        let record = dated("2026-10-05-a", "2026-10-05");
        let taxonomy = taxonomy();
        let mut sink = MemorySink::default();
        let mut generator = Generator::new(&taxonomy, README, &mut sink).with_limit(10);
        let reason = generator
            .push(record)
            .and_then(|()| generator.finish())
            .unwrap_err();
        assert!(
            reason.contains("2026-10-05-a alone is over the 10 byte limit"),
            "{reason}"
        );
    }

    #[test]
    fn plan_parts_of_no_records_is_no_parts() {
        assert!(plan_parts(&[], 100).unwrap().is_empty());
    }

    #[test]
    fn plan_parts_keeps_a_week_that_fits_in_one_run() {
        let record = dated("2026-10-05-a", "2026-10-05");
        let refs = [&record];
        assert_eq!(plan_parts(&refs, MAX_GENERATED_BYTES).unwrap(), vec![0..1]);
    }

    #[test]
    fn a_week_names_its_iso_year_and_week() {
        assert_eq!(week_name(Date::parse("2026-10-05").unwrap()), "2026-W41");
        assert_eq!(week_name(Date::parse("2027-01-01").unwrap()), "2026-W53");
    }
}
