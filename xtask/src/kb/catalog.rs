//! `kb catalog`: the documentation catalog, built from each doc's frontmatter.
//!
//! Only the text between the two marker lines of the target file is generated;
//! everything outside them is kept byte for byte. This module computes the new
//! content and never writes: the caller does.

use super::frontmatter::{self, LineIndex, SplitError};
use super::links::mask_code_spans;
use super::{
    display_prefix, finding_line, join_display, md_files, parse_yaml, pretty, Finding, Status,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const START: &str = "<!-- kb:catalog:start -->";
const END: &str = "<!-- kb:catalog:end -->";
/// Directories directly under the root that the catalog leaves out: history and
/// retired documents. Directories starting with `_` are left out at any depth.
const SKIP_TOP: [&str; 3] = ["_archive", "specs", "superpowers"];
const TABLE_HEAD: &str = "| Doc | Summary | Keywords |\n|-----|---------|----------|\n";

pub struct Catalog {
    pub status: Status,
    /// Docs listed in the catalog.
    pub docs: usize,
    /// Docs read, listed or not.
    pub examined: usize,
    pub findings: Vec<Finding>,
    pub note: Option<String>,
    /// New content of the target file; `None` when there is nothing to write.
    pub write: Option<String>,
}

impl Catalog {
    /// 1 for broken markers, for docs read with none listed, and for `--check`
    /// on anything but `ok`.
    pub fn exit_code(&self, check: bool) -> u8 {
        let none_listed = self.examined > 0 && self.docs == 0;
        u8::from(
            self.status == Status::Error || none_listed || (check && self.status != Status::Ok),
        )
    }

    /// `kb: <status> docs=<listed> examined=<read> errors=<e>`
    fn summary_line(&self) -> String {
        format!(
            "kb: {} docs={} examined={} errors={}",
            self.status.word(),
            self.docs,
            self.examined,
            self.findings.len()
        )
    }
}

/// The docs under the root: how many were read and the table rows by folder.
#[derive(Default)]
struct Collected {
    examined: usize,
    docs: usize,
    groups: BTreeMap<String, Vec<String>>,
}

pub fn run(root: &Path, file: &Path, repo_root: &Path, check: bool) -> Result<Catalog, String> {
    let name = display_prefix(file, repo_root);
    let old =
        fs::read_to_string(file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let (head_end, tail_start) = match markers(&old) {
        Ok(span) => span,
        Err((line, message)) => {
            return Ok(Catalog {
                status: Status::Error,
                docs: 0,
                examined: 0,
                findings: vec![Finding::error("catalog-markers", &name, line, message)],
                note: None,
                write: None,
            })
        }
    };
    if root.exists() && !root.is_dir() {
        return Err(format!("root `{}` is not a directory", root.display()));
    }
    let mut findings = Vec::new();
    let found = if root.is_dir() {
        collect(root, file, repo_root, &mut findings)?
    } else {
        Collected::default()
    };
    findings.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));

    if found.examined == 0 {
        return Ok(Catalog {
            status: Status::Empty,
            docs: 0,
            examined: 0,
            findings,
            note: Some(format!(
                "no documentation file under `{}`; nothing written",
                display_prefix(root, repo_root)
            )),
            write: None,
        });
    }

    // Writing now would replace the tables with nothing.
    if found.docs == 0 {
        return Ok(Catalog {
            status: Status::Partial,
            docs: 0,
            examined: found.examined,
            findings,
            note: Some("no doc can be listed; nothing written".to_string()),
            write: None,
        });
    }

    let new = format!(
        "{}{}{}",
        &old[..head_end],
        render_tables(&found.groups),
        &old[tail_start..]
    );
    let mut status = if findings.is_empty() {
        Status::Ok
    } else {
        Status::Partial
    };
    let mut note = None;
    let mut write = None;
    if new == old {
        note = Some(format!("`{name}` is up to date"));
    } else if check {
        findings.push(Finding::error(
            "catalog-stale",
            &name,
            first_difference(&old, &new),
            "differs from the generated catalog from this line on; run `cargo xtask kb catalog`"
                .to_string(),
        ));
        if status == Status::Ok {
            status = Status::Stale;
        }
    } else {
        note = Some(format!("wrote `{name}`"));
        write = Some(new);
    }
    Ok(Catalog {
        status,
        docs: found.docs,
        examined: found.examined,
        findings,
        note,
        write,
    })
}

/// The span to replace: from the end of the start marker line to the start of
/// the end marker line. A marker is a line of its own; anything but exactly one
/// of each, in order, is an error `(line, message)`.
fn markers(text: &str) -> Result<(usize, usize), (usize, String)> {
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    let mut offset = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let next = offset + line.len();
        match line.trim_start_matches('\u{feff}').trim() {
            START => starts.push((i + 1, next)),
            END => ends.push((i + 1, offset)),
            _ => {}
        }
        offset = next;
    }
    for (marker, found) in [(START, &starts), (END, &ends)] {
        match found.as_slice() {
            [] => return Err((1, format!("no `{marker}` line"))),
            [_] => {}
            [_, second, ..] => return Err((second.0, format!("`{marker}` is repeated"))),
        }
    }
    let ((start_line, head_end), (end_line, tail_start)) = (starts[0], ends[0]);
    if end_line < start_line {
        return Err((end_line, format!("`{END}` comes before `{START}`")));
    }
    Ok((head_end, tail_start))
}

fn canonical(path: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(path).map_err(|e| format!("cannot resolve {}: {e}", path.display()))
}

/// Reads every doc in scope, except the target file itself.
fn collect(
    root: &Path,
    file: &Path,
    repo_root: &Path,
    findings: &mut Vec<Finding>,
) -> Result<Collected, String> {
    let prefix = display_prefix(root, repo_root);
    let target = canonical(file)?;
    // Links start at the directory that holds the target.
    let base = canonical(file.parent().unwrap_or(file))?;
    let real_root = canonical(root)?;
    let mut found = Collected::default();
    for rel in md_files(root, &SKIP_TOP, &[])? {
        let group = rel.rsplit_once('/').map_or("", |(dir, _)| dir);
        let path = real_root.join(&rel);
        if group.split('/').any(|d| d.starts_with('_')) || path == target {
            continue;
        }
        let shown = join_display(&prefix, &rel);
        let bytes = fs::read(&path).map_err(|e| format!("cannot read {shown}: {e}"))?;
        found.examined += 1;
        if let Some(cells) = entry(&shown, &bytes, findings) {
            let [title, summary, keywords] = cells.map(|c| escape_pipes(&c));
            let title = escape_link_text(&title);
            let link = link_target(&relative(&base, &path));
            found
                .groups
                .entry(group.to_string())
                .or_default()
                .push(format!("| [{title}]({link}) | {summary} | {keywords} |\n"));
            found.docs += 1;
        }
    }
    Ok(found)
}

/// `[title, summary, keywords]` of one doc, or `None` with findings saying why.
fn entry(file: &str, bytes: &[u8], findings: &mut Vec<Finding>) -> Option<[String; 3]> {
    let mut bad = |line: usize, message: String| {
        findings.push(Finding::error("frontmatter", file, line, message));
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        bad(1, "file is not valid UTF-8".to_string());
        return None;
    };
    let split = match frontmatter::split(text) {
        Ok(s) => s,
        Err(SplitError::Missing) => {
            bad(
                1,
                "no frontmatter: `title` and `summary` are required".to_string(),
            );
            return None;
        }
        Err(SplitError::Unterminated) => {
            bad(1, "frontmatter is not closed by a `---` line".to_string());
            return None;
        }
    };
    let value = match parse_yaml(split.fm) {
        Ok(v) => v,
        Err((message, line)) => {
            let line = line.map_or(split.fm_first_line, |l| {
                split.fm_first_line + l.saturating_sub(1)
            });
            bad(line, format!("frontmatter is not valid YAML: {message}"));
            return None;
        }
    };
    let index = LineIndex::new(split.fm, split.fm_first_line);
    let title = required(&value, &index, "title", "missing-title", file, findings);
    let summary = required(&value, &index, "summary", "missing-summary", file, findings);
    let keywords = keywords(&value);
    if keywords.is_none() {
        findings.push(Finding::error(
            "frontmatter",
            file,
            index.key("keywords").unwrap_or(1),
            "`keywords` must be a list of words".to_string(),
        ));
    }
    Some([title?, summary?, keywords?])
}

/// A field that must be a non-empty string, on one line.
fn required(
    value: &Value,
    index: &LineIndex,
    key: &str,
    rule: &'static str,
    file: &str,
    findings: &mut Vec<Finding>,
) -> Option<String> {
    let text = value
        .get(key)
        .and_then(Value::as_str)
        .map(one_line)
        .filter(|s| !s.is_empty());
    if text.is_none() {
        findings.push(Finding::error(
            rule,
            file,
            index.key(key).unwrap_or(1),
            format!("`{key}` must be a non-empty string"),
        ));
    }
    text
}

/// Optional: absent is an empty cell; `None` means it has the wrong shape.
fn keywords(value: &Value) -> Option<String> {
    let word = |v: &Value| match v {
        Value::String(s) => Some(one_line(s)),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    };
    match value.get("keywords") {
        None | Some(Value::Null) => Some(String::new()),
        Some(Value::Array(a)) => a
            .iter()
            .map(word)
            .collect::<Option<Vec<_>>>()
            .map(|w| w.join(", ")),
        Some(_) => None,
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Escapes each `|` that is not escaped already.
fn escape_pipes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut escaped = false;
    for c in s.chars() {
        if c == '|' && !escaped {
            out.push('\\');
        }
        escaped = c == '\\' && !escaped;
        out.push(c);
    }
    out
}

/// Escapes the brackets that would end the link text: those outside code spans
/// that are not escaped already. A lone trailing backslash is doubled, so it
/// does not escape the closing bracket.
fn escape_link_text(s: &str) -> String {
    // Same byte length as `s`, with code spans blanked.
    let masked = mask_code_spans(s);
    let mut out = String::with_capacity(s.len());
    let mut escaped = false;
    for (i, c) in s.char_indices() {
        let in_code = masked.as_bytes().get(i) == Some(&b' ');
        if (c == '[' || c == ']') && !escaped && !in_code {
            out.push('\\');
        }
        escaped = c == '\\' && !escaped && !in_code;
        out.push(c);
    }
    if escaped {
        out.push('\\');
    }
    out
}

/// `to` as seen from the directory `from_dir`; both are canonical.
fn relative(from_dir: &Path, to: &Path) -> String {
    let from: Vec<_> = from_dir.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec!["..".to_string(); from.len() - common];
    parts.extend(
        to[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    parts.join("/")
}

/// Percent-encodes the characters that would end a link or a table cell.
fn link_target(path: &str) -> String {
    path.chars()
        .map(|c| match c {
            ' ' | '(' | ')' | '<' | '>' | '|' | '%' | '#' | '?' => format!("%{:02X}", u32::from(c)),
            _ => c.to_string(),
        })
        .collect()
}

/// One table per folder, the top level first, then by folder name.
fn render_tables(groups: &BTreeMap<String, Vec<String>>) -> String {
    let mut s = String::new();
    for (group, rows) in groups {
        let heading = if group.is_empty() { "Top level" } else { group };
        s.push_str(&format!("\n### {heading}\n\n{TABLE_HEAD}"));
        s.extend(rows.iter().map(String::as_str));
    }
    s.push('\n');
    s
}

/// The first line (from 1) where the two texts differ.
fn first_difference(a: &str, b: &str) -> usize {
    1 + a
        .split_inclusive('\n')
        .zip(b.split_inclusive('\n'))
        .take_while(|(x, y)| x == y)
        .count()
}

pub fn render_text(c: &Catalog) -> String {
    let mut s = String::new();
    for f in &c.findings {
        s.push_str(&finding_line(f));
    }
    if let Some(note) = &c.note {
        s.push_str(&format!("note: {note}\n"));
    }
    s.push_str(&c.summary_line());
    s.push('\n');
    s
}

#[derive(Serialize)]
struct Summary {
    docs: usize,
    examined: usize,
    errors: usize,
}

#[derive(Serialize)]
struct CatalogJson<'a> {
    status: Status,
    summary: Summary,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: &'a Option<String>,
    findings: &'a [Finding],
}

pub fn render_json(c: &Catalog) -> Result<String, String> {
    pretty(&CatalogJson {
        status: c.status,
        summary: Summary {
            docs: c.docs,
            examined: c.examined,
            errors: c.findings.len(),
        },
        note: &c.note,
        findings: &c.findings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_only_bare_pipes() {
        assert_eq!(escape_pipes(r"a|b \| c \\| d"), r"a\|b \| c \\\| d");
    }
}
