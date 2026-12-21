//! Frontmatter splitting and `file:line` lookup.
//!
//! YAML crates give no spans for parsed values, so lines for frontmatter edges
//! and findings come from scanning the frontmatter text for the key and the
//! list item. Lines are 1-based file lines (the opening `---` is line 1).

/// A node file split at its frontmatter.
pub struct Split<'a> {
    /// The YAML between the two `---` lines.
    pub fm: &'a str,
    /// File line of the first frontmatter line (always 2).
    pub fm_first_line: usize,
    /// Everything after the closing `---`.
    pub body: &'a str,
    /// File line of the first body line.
    pub body_first_line: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SplitError {
    /// The first line is not `---`.
    Missing,
    /// There is an opening `---` but no closing one.
    Unterminated,
}

fn is_delimiter(line: &str) -> bool {
    line.trim_end() == "---"
}

pub fn split(text: &str) -> Result<Split<'_>, SplitError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut lines = text.split_inclusive('\n').enumerate();
    let Some((_, first)) = lines.next() else {
        return Err(SplitError::Missing);
    };
    if !is_delimiter(first) {
        return Err(SplitError::Missing);
    }
    let fm_start = first.len();
    let mut offset = fm_start;
    for (i, line) in lines {
        if is_delimiter(line) {
            return Ok(Split {
                fm: &text[fm_start..offset],
                fm_first_line: 2,
                body: &text[offset + line.len()..],
                body_first_line: i + 2,
            });
        }
        offset += line.len();
    }
    Err(SplitError::Unterminated)
}

/// Locates top-level keys and list items inside a frontmatter block.
pub struct LineIndex {
    lines: Vec<String>,
    first_line: usize,
}

impl LineIndex {
    pub fn new(fm: &str, first_line: usize) -> Self {
        Self {
            lines: fm.lines().map(str::to_string).collect(),
            first_line,
        }
    }

    fn key_position(&self, key: &str) -> Option<usize> {
        self.lines.iter().position(|l| {
            l.strip_prefix(key)
                .is_some_and(|rest| rest.trim_start().starts_with(':'))
        })
    }

    fn abs(&self, index: usize) -> usize {
        self.first_line + index
    }

    /// File line of the top-level `key:`.
    pub fn key(&self, key: &str) -> Option<usize> {
        self.key_position(key).map(|p| self.abs(p))
    }

    /// File line of item `idx` of the list under `key`. A flow list
    /// (`key: [a, b]`) and anything unrecognised point at the key line.
    pub fn item(&self, key: &str, idx: usize) -> Option<usize> {
        let k = self.key_position(key)?;
        let after_key = self.lines[k][key.len()..].trim_start();
        let value = after_key.strip_prefix(':').unwrap_or(after_key);
        let value = value.split(" #").next().unwrap_or("").trim();
        if !value.is_empty() && !value.starts_with('#') {
            return Some(self.abs(k));
        }
        let mut seen = 0;
        for (j, line) in self.lines.iter().enumerate().skip(k + 1) {
            let t = line.trim_start();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            if t == "-" || t.starts_with("- ") {
                if seen == idx {
                    return Some(self.abs(j));
                }
                seen += 1;
            } else if !line.starts_with([' ', '\t']) {
                break;
            }
        }
        Some(self.abs(k))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_numbers_lines() {
        let s = split("---\nid: a\n---\nbody\nmore\n").unwrap();
        assert_eq!(s.fm, "id: a\n");
        assert_eq!(s.fm_first_line, 2);
        assert_eq!(s.body, "body\nmore\n");
        assert_eq!(s.body_first_line, 4);
    }

    #[test]
    fn handles_crlf_bom_and_empty_frontmatter() {
        let s = split("\u{feff}---\r\nid: a\r\n---\r\nx\r\n").unwrap();
        assert_eq!(s.fm, "id: a\r\n");
        assert_eq!(s.body_first_line, 4);
        let s = split("---\n---\nbody").unwrap();
        assert_eq!(s.fm, "");
        assert_eq!(s.body, "body");
        assert_eq!(s.body_first_line, 3);
    }

    #[test]
    fn rejects_missing_and_unterminated() {
        assert_eq!(split("").err(), Some(SplitError::Missing));
        assert_eq!(split("# h\n").err(), Some(SplitError::Missing));
        assert_eq!(split("---\nid: a\n").err(), Some(SplitError::Unterminated));
    }

    #[test]
    fn finds_keys_and_list_items() {
        let fm = "id: a\nidentifier: z\naliases:\n  - x\n  # c\n  - y\nmodules: [m1, m2]\n\
                  verified_by:   # none\ndepends_on:\n- d1\n- d2\nstatus: current\n";
        let ix = LineIndex::new(fm, 2);
        assert_eq!(ix.key("id"), Some(2));
        assert_eq!(ix.key("status"), Some(13));
        assert_eq!(ix.key("nope"), None);
        assert_eq!(ix.item("aliases", 0), Some(5));
        assert_eq!(ix.item("aliases", 1), Some(7));
        assert_eq!(ix.item("aliases", 9), Some(4), "out of range: key line");
        assert_eq!(ix.item("modules", 1), Some(8), "flow list: key line");
        assert_eq!(ix.item("verified_by", 0), Some(9), "empty: key line");
        assert_eq!(ix.item("depends_on", 1), Some(12), "items at column 0");
    }
}
