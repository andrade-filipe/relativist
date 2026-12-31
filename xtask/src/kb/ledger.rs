//! Migration ledger rules (`_migration/ledger.csv`), per `_migration/SCHEMA.md`.
//!
//! Header `spec,item,summary,fate,target,reason`; `fate` is one of
//! node/test/merged/dropped; `reason` is required for dropped and merged;
//! `target` must resolve; every alias of a node is a ledger item `spec/item`
//! whose fate is node, merged or test and whose target is that node.

use super::{Finding, Node, Repo};
use std::collections::BTreeMap;

pub const HEADER: [&str; 6] = ["spec", "item", "summary", "fate", "target", "reason"];
const FATES: [&str; 4] = ["node", "test", "merged", "dropped"];

/// Parsed ledger row: `(line, fields)`.
type Record = (usize, Vec<String>);

/// RFC 4180 subset: comma separated, `"` quoting with `""` escapes, quoted
/// fields may span lines. Returns records with the line they start on.
fn parse_csv(text: &str) -> Result<Vec<Record>, usize> {
    let mut records = Vec::new();
    let mut fields: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut line = 1;
    let mut start = 1;
    let mut chars = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .peekable();
    let mut any = false;
    while let Some(c) = chars.next() {
        any = true;
        if in_quotes {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => in_quotes = false,
                '\n' => {
                    line += 1;
                    field.push('\n');
                }
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => in_quotes = true,
            ',' => fields.push(std::mem::take(&mut field)),
            '\r' => {}
            '\n' => {
                fields.push(std::mem::take(&mut field));
                if !(fields.len() == 1 && fields[0].is_empty()) {
                    records.push((start, std::mem::take(&mut fields)));
                }
                fields.clear();
                line += 1;
                start = line;
                any = false;
            }
            _ => field.push(c),
        }
    }
    if in_quotes {
        return Err(start);
    }
    if any {
        fields.push(field);
        records.push((start, fields));
    }
    Ok(records)
}

struct Row {
    line: usize,
    fate: String,
    target: String,
}

pub fn check(text: &str, file: &str, nodes: &[Node], repo: &Repo, findings: &mut Vec<Finding>) {
    let err = |rule: &'static str, line: usize, msg: String| Finding::error(rule, file, line, msg);
    let records = match parse_csv(text) {
        Ok(r) => r,
        Err(line) => {
            findings.push(err(
                "ledger-columns",
                line,
                "unterminated quoted field".into(),
            ));
            return;
        }
    };
    let Some((hline, header)) = records.first() else {
        findings.push(err(
            "ledger-header",
            1,
            format!("empty ledger; expected header `{}`", HEADER.join(",")),
        ));
        return;
    };
    if header.iter().map(String::as_str).ne(HEADER) {
        findings.push(err(
            "ledger-header",
            *hline,
            format!(
                "header is `{}`; expected `{}`",
                header.join(","),
                HEADER.join(",")
            ),
        ));
        return;
    }

    let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let mut rows: BTreeMap<(String, String), Row> = BTreeMap::new();
    for (line, f) in records.iter().skip(1) {
        let line = *line;
        if f.len() != HEADER.len() {
            findings.push(err(
                "ledger-columns",
                line,
                format!("row has {} fields; expected {}", f.len(), HEADER.len()),
            ));
            continue;
        }
        let (spec, item, fate, target, reason) = (&f[0], &f[1], &f[3], &f[4], &f[5]);
        if spec.trim().is_empty() || item.trim().is_empty() {
            findings.push(err(
                "ledger-columns",
                line,
                "`spec` and `item` must not be empty".into(),
            ));
            continue;
        }
        let key = (spec.clone(), item.clone());
        if let Some(first) = rows.get(&key) {
            findings.push(err(
                "ledger-duplicate",
                line,
                format!("{spec}/{item} already has a row at line {}", first.line),
            ));
            continue;
        }
        rows.insert(
            key,
            Row {
                line,
                fate: fate.clone(),
                target: target.clone(),
            },
        );
        if !FATES.contains(&fate.as_str()) {
            findings.push(err(
                "ledger-fate",
                line,
                format!("fate `{fate}` is not one of {}", FATES.join(", ")),
            ));
            continue;
        }
        if (fate == "dropped" || fate == "merged") && reason.trim().is_empty() {
            findings.push(err(
                "ledger-reason",
                line,
                format!("{spec}/{item}: `reason` is required for fate `{fate}`"),
            ));
        }
        let problem = match fate.as_str() {
            "node" | "merged" => (!ids.contains(&target.as_str()))
                .then(|| format!("target `{target}` is not a node id")),
            "test" => repo.test_exists(target).err(),
            // dropped: where the code already says it; a path or a node id.
            _ => (!ids.contains(&target.as_str()) && repo.path_exists(target).is_err())
                .then(|| format!("target `{target}` is neither a node id nor an existing path")),
        };
        if let Some(msg) = problem {
            findings.push(err("ledger-target", line, format!("{spec}/{item}: {msg}")));
        }
    }

    for n in nodes {
        for (i, alias) in n.aliases.iter().enumerate() {
            let line = n.index.item("aliases", i).unwrap_or(1);
            let nfile = n.file.as_str();
            let bad = |msg: String| Finding::error("ledger-alias", nfile, line, msg);
            let Some((spec, item)) = alias.split_once('/') else {
                findings.push(bad(format!("alias `{alias}` is not `spec/item`")));
                continue;
            };
            let Some(row) = rows.get(&(spec.to_string(), item.to_string())) else {
                findings.push(bad(format!("alias `{alias}` has no row in the ledger")));
                continue;
            };
            let msg = match row.fate.as_str() {
                "node" | "merged" if row.target != n.id => Some(format!(
                    "alias `{alias}`: ledger line {} sends it to `{}`, not to this node",
                    row.line, row.target
                )),
                "test" if !n.verified_by.contains(&row.target) => Some(format!(
                    "alias `{alias}`: ledger line {} makes `{}` the spec, but this node does not list it in `verified_by`",
                    row.line, row.target
                )),
                "node" | "merged" | "test" => None,
                other => Some(format!(
                    "alias `{alias}`: ledger line {} has fate `{other}`; an alias needs node, merged or test",
                    row.line
                )),
            };
            if let Some(m) = msg {
                findings.push(bad(m));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_commas_crlf_and_line_numbers() {
        let r = parse_csv("a,b\r\n\"x, y\",\"he said \"\"hi\"\"\"\n\n\"multi\nline\",z\nlast,row")
            .unwrap();
        assert_eq!(r[0], (1, vec!["a".into(), "b".into()]));
        assert_eq!(r[1], (2, vec!["x, y".into(), "he said \"hi\"".into()]));
        assert_eq!(r[2], (4, vec!["multi\nline".into(), "z".into()]));
        assert_eq!(r[3], (6, vec!["last".into(), "row".into()]));
        assert_eq!(r.len(), 4);
    }

    #[test]
    fn csv_unterminated_quote_reports_start_line() {
        assert_eq!(parse_csv("a,b\n\"oops,c\n").err(), Some(2));
    }

    #[test]
    fn csv_trailing_empty_fields_are_kept() {
        let r = parse_csv("a,b,\n").unwrap();
        assert_eq!(r[0].1, vec!["a", "b", ""]);
    }
}
