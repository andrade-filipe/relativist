//! Wikilink extraction from a node body: `[[<id>]]`, `[[<id>|label]]`,
//! `[[<id>#anchor]]`. Occurrences inside fenced code blocks and inline code
//! spans are not links.

#[derive(Debug, PartialEq, Eq)]
pub struct WikiLink {
    /// File line of the occurrence.
    pub line: usize,
    /// The target with label and anchor removed (a node id or an alias).
    pub target: String,
}

/// Returns the fence marker (`` ` `` or `~`, run length) when `line` opens a fence.
fn fence_open(line: &str) -> Option<(char, usize)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let t = &line[indent..];
    let ch = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let run = t.chars().take_while(|c| *c == ch).count();
    if run < 3 {
        return None;
    }
    // A backtick fence's info string cannot contain a backtick (that is a code span).
    if ch == '`' && t[run..].contains('`') {
        return None;
    }
    Some((ch, run))
}

fn fence_close(line: &str, open: (char, usize)) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return false;
    }
    let t = line[indent..].trim_end();
    let run = t.chars().take_while(|c| *c == open.0).count();
    run >= open.1 && run == t.chars().count()
}

/// Replaces inline code spans (backticks included) with spaces.
pub(super) fn mask_code_spans(line: &str) -> String {
    let b = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'`' {
            // Copy one full char.
            let ch = line[i..].chars().next().unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let run = b[i..].iter().take_while(|c| **c == b'`').count();
        // Closing run: exactly the same length, later on the line.
        let mut j = i + run;
        let mut close = None;
        while j < b.len() {
            if b[j] == b'`' {
                let r = b[j..].iter().take_while(|c| **c == b'`').count();
                if r == run {
                    close = Some(j + r);
                    break;
                }
                j += r;
            } else {
                j += 1;
            }
        }
        match close {
            Some(end) => {
                out.push_str(&" ".repeat(end - i));
                i = end;
            }
            None => {
                // No closer on this line: the backticks are literal.
                out.push_str(&line[i..i + run]);
                i += run;
            }
        }
    }
    out
}

fn extract(line: &str, line_no: usize, out: &mut Vec<WikiLink>) {
    let masked = mask_code_spans(line);
    let mut rest = masked.as_str();
    while let Some(open) = rest.find("[[") {
        let after = &rest[open + 2..];
        let Some(close) = after.find("]]") else { break };
        let inner = &after[..close];
        if inner.contains('[') || inner.contains(']') {
            // Not a plain wikilink; resume just after the first bracket.
            rest = &rest[open + 1..];
            continue;
        }
        let target = inner.split('|').next().unwrap_or("");
        let target = target.split('#').next().unwrap_or("");
        let target = target.trim().trim_end_matches('\\').trim();
        if !target.is_empty() {
            out.push(WikiLink {
                line: line_no,
                target: target.to_string(),
            });
        }
        rest = &after[close + 2..];
    }
}

/// Scans `body`, whose first line is file line `first_line`.
pub fn scan(body: &str, first_line: usize) -> Vec<WikiLink> {
    let mut links = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    for (i, line) in body.lines().enumerate() {
        match fence {
            Some(open) => {
                if fence_close(line, open) {
                    fence = None;
                }
            }
            None => {
                if let Some(open) = fence_open(line) {
                    fence = Some(open);
                } else {
                    extract(line, first_line + i, &mut links);
                }
            }
        }
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets(body: &str) -> Vec<(usize, String)> {
        scan(body, 10)
            .into_iter()
            .map(|l| (l.line, l.target))
            .collect()
    }

    #[test]
    fn plain_label_anchor_and_escaped_pipe() {
        let t =
            targets("a [[concept/a]] b [[concept/b|label]] c [[concept/c#sec]] [[concept/d\\|x]]");
        let names: Vec<&str> = t.iter().map(|x| x.1.as_str()).collect();
        assert_eq!(names, ["concept/a", "concept/b", "concept/c", "concept/d"]);
        assert!(t.iter().all(|x| x.0 == 10));
    }

    #[test]
    fn code_spans_and_fences_are_not_links() {
        let body = "x `[[concept/span]]` y ``[[concept/double]] ` z`` w [[concept/real]]\n\
                    ```rust\n[[concept/fenced]]\n```\n\
                    ~~~\n[[concept/tilde]]\n~~~\n\
                    after [[concept/after]]\n";
        let t = targets(body);
        assert_eq!(
            t,
            vec![
                (10, "concept/real".to_string()),
                (17, "concept/after".to_string())
            ]
        );
    }

    #[test]
    fn unclosed_fence_swallows_the_rest_and_lone_backtick_is_literal() {
        assert_eq!(targets("```\n[[concept/a]]\n[[concept/b]]"), vec![]);
        let t = targets("a ` b [[concept/a]]");
        assert_eq!(t, vec![(10, "concept/a".to_string())]);
    }

    #[test]
    fn longer_closing_fence_and_indented_fence() {
        assert_eq!(
            targets("   ````\n[[concept/a]]\n   `````\n[[concept/b]]"),
            vec![(13, "concept/b".to_string())]
        );
        // A shorter run does not close the fence.
        assert_eq!(
            targets("````\n```\n[[concept/a]]\n````\n[[concept/b]]"),
            vec![(14, "concept/b".to_string())]
        );
    }

    #[test]
    fn malformed_brackets_and_empty_targets_are_ignored() {
        assert_eq!(
            targets("[[ ]] [[#only-anchor]] [[a [b]] c]] [[concept/ok]]"),
            vec![(10, "concept/ok".to_string())]
        );
        assert_eq!(targets("[[unterminated"), vec![]);
    }

    #[test]
    fn non_ascii_text_is_preserved_around_spans() {
        assert_eq!(
            targets("áé `código` [[concept/x]] ü"),
            vec![(10, "concept/x".to_string())]
        );
    }
}
