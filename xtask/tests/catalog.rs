//! Black-box tests of `xtask kb catalog` against fixture trees.
//!
//! Every fixture is a tiny repository (`docs/` with a `docs/README.md` that
//! carries the two markers). A test that may write works on a scratch copy.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("catalog")
        .join(name)
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("spawn xtask")
}

/// `kb catalog` over a fixture repository, with extra arguments.
fn catalog(repo: &Path, extra: &[&str]) -> Output {
    let repo = repo.display().to_string();
    let mut args = vec!["kb", "catalog", "--repo-root", &repo];
    args.extend_from_slice(extra);
    xtask(&args)
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).expect("utf-8 stdout")
}

fn last_line(o: &Output) -> String {
    stdout(o).lines().last().unwrap_or_default().to_string()
}

fn code(o: &Output) -> i32 {
    o.status
        .code()
        .unwrap_or_else(|| panic!("xtask was killed by a signal (panic abort?): {o:?}"))
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("cannot read {}: {e}", p.display()))
}

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A writable copy of a fixture.
fn scratch(name: &str, test: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xtask-catalog-test-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    copy_tree(&fixture(name), &d);
    d
}

fn readme(repo: &Path) -> PathBuf {
    repo.join("docs").join("README.md")
}

#[test]
fn up_to_date_tree_passes_check_and_skips_history_and_templates() {
    let o = catalog(&fixture("ok"), &["--check"]);
    assert_eq!(code(&o), 0, "{o:?}");
    assert_eq!(last_line(&o), "kb: ok docs=3 examined=3 errors=0");
}

#[test]
fn writing_an_up_to_date_tree_changes_nothing() {
    let repo = scratch("ok", "unchanged");
    let before = read(&readme(&repo));
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    assert_eq!(read(&readme(&repo)), before);
}

#[test]
fn stale_check_exits_1_names_the_first_differing_line_and_writes_nothing() {
    let repo = scratch("stale", "stale-check");
    let before = read(&readme(&repo));
    let o = catalog(&repo, &["--check"]);
    assert_eq!(code(&o), 1, "{o:?}");
    let out = stdout(&o);
    assert!(
        out.contains("error: docs/README.md:9: [catalog-stale] "),
        "{out}"
    );
    assert_eq!(last_line(&o), "kb: stale docs=1 examined=1 errors=1");
    assert_eq!(read(&readme(&repo)), before);
}

#[test]
fn write_keeps_the_text_outside_the_markers_and_is_idempotent() {
    let repo = scratch("stale", "idempotent");
    let before = read(&readme(&repo));
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    let once = read(&readme(&repo));
    assert_eq!(once, before.replace("An old summary.", "The new summary."));
    assert_eq!(code(&catalog(&repo, &[])), 0);
    assert_eq!(read(&readme(&repo)), once);
    assert_eq!(code(&catalog(&repo, &["--check"])), 0);
}

#[test]
fn links_are_relative_to_the_target_file() {
    let repo = scratch("ok", "links");
    let index = repo.join("docs").join("guides").join("INDEX.md");
    fs::write(
        &index,
        "<!-- kb:catalog:start -->\n<!-- kb:catalog:end -->\n",
    )
    .unwrap();
    // `docs/README.md` is an ordinary doc when another file is the target.
    let o = catalog(&repo, &["--file", &index.display().to_string()]);
    assert_eq!(code(&o), 0, "{o:?}");
    let text = read(&index);
    assert!(text.contains("](a.md) |"), "{text}");
    assert!(text.contains("](../top.md) |"), "{text}");
    assert!(text.contains("](../README.md) |"), "{text}");
    assert!(!text.contains("INDEX.md"), "{text}");
}

#[test]
fn missing_title_or_summary_is_a_finding_with_file_and_line() {
    let repo = scratch("missing", "missing");
    let o = catalog(&repo, &["--format", "json"]);
    assert_eq!(code(&o), 0, "report mode: {o:?}");
    let v: Value = serde_json::from_str(&stdout(&o)).unwrap();
    assert_eq!(v["status"], "partial", "{v}");
    assert_eq!(
        v["summary"],
        json!({"docs": 1, "examined": 5, "errors": 4}),
        "{v}"
    );
    let found: Vec<(&str, &str, u64)> = v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["rule"].as_str().unwrap(),
                f["file"].as_str().unwrap(),
                f["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("missing-summary", "docs/blank.md", 3),
            ("missing-summary", "docs/no-summary.md", 1),
            ("missing-title", "docs/no-title.md", 1),
            ("frontmatter", "docs/plain.md", 1),
        ],
        "{v}"
    );
    let written = read(&readme(&repo));
    assert!(written.contains("[Good](good.md)"), "{written}");
    assert!(!written.contains("no-title"), "{written}");
    // The file now matches, and `--check` still fails: a doc is left out.
    assert_eq!(code(&catalog(&repo, &["--check"])), 1);
}

#[test]
fn no_docs_is_empty_writes_nothing_and_fails_check() {
    let repo = scratch("empty", "empty");
    let before = read(&readme(&repo));
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    assert_eq!(last_line(&o), "kb: empty docs=0 examined=0 errors=0");
    assert_eq!(read(&readme(&repo)), before);
    assert_eq!(code(&catalog(&repo, &["--check"])), 1);
    // A root that does not exist is empty too.
    let gone = repo.join("nowhere").display().to_string();
    let o = catalog(&repo, &["--root", &gone, "--check"]);
    assert_eq!(code(&o), 1, "{o:?}");
    assert_eq!(last_line(&o), "kb: empty docs=0 examined=0 errors=0");
}

#[test]
fn broken_markers_exit_1_and_nothing_is_written() {
    let repo = scratch("ok", "markers");
    for (name, line) in [
        ("none.md", 1),
        ("no-end.md", 1),
        ("repeated.md", 4),
        ("inverted.md", 3),
    ] {
        let target = repo.join(name);
        fs::copy(fixture("markers").join(name), &target).unwrap();
        let before = read(&target);
        let path = target.display().to_string();
        for extra in [vec!["--file", &path], vec!["--file", &path, "--check"]] {
            let o = catalog(&repo, &extra);
            assert_eq!(code(&o), 1, "{name}: {o:?}");
            let out = stdout(&o);
            assert!(
                out.contains(&format!("error: {name}:{line}: [catalog-markers] ")),
                "{name}: {out}"
            );
            assert_eq!(last_line(&o), "kb: error docs=0 examined=0 errors=1");
            assert_eq!(read(&target), before, "{name}");
        }
    }
}

#[test]
fn usage_errors_and_unreadable_targets_exit_2() {
    let ok = fixture("ok");
    assert_eq!(code(&catalog(&ok, &["--check", "--strict"])), 2);
    assert_eq!(code(&catalog(&ok, &["--check", "--out", "x"])), 2);
    assert_eq!(code(&catalog(&ok, &["--check=true"])), 2);
    assert_eq!(code(&catalog(&ok, &["--check", "--format", "yaml"])), 2);
    assert_eq!(code(&xtask(&["kb", "check", "--file", "x"])), 2);
    assert_eq!(code(&xtask(&["kb", "check", "--check"])), 2);
    let gone = ok.join("docs").join("nowhere.md").display().to_string();
    assert_eq!(code(&catalog(&ok, &["--check", "--file", &gone])), 2);
    let file = ok.join("docs").join("top.md").display().to_string();
    assert_eq!(code(&catalog(&ok, &["--check", "--root", &file])), 2);
}

const EMPTY_BLOCK: &str = "<!-- kb:catalog:start -->\n<!-- kb:catalog:end -->\n";

/// A scratch repository: `docs/README.md` with `target`, and the given docs.
fn tree(test: &str, target: &str, docs: &[(&str, &str)]) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xtask-catalog-test-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("docs")).unwrap();
    fs::write(readme(&d), target).unwrap();
    for (name, content) in docs {
        fs::write(d.join("docs").join(name), content).unwrap();
    }
    d
}

/// A doc with a YAML single-quoted title, so backslashes are literal.
fn titled(title: &str) -> String {
    format!("---\ntitle: '{title}'\nsummary: S.\n---\n")
}

#[test]
fn docs_read_but_none_listed_writes_nothing_and_exits_1() {
    let before = "<!-- kb:catalog:start -->\nAn old table.\n<!-- kb:catalog:end -->\n";
    let repo = tree(
        "none-listed",
        before,
        &[("no-summary.md", "---\ntitle: T\n---\n")],
    );
    for extra in [vec![], vec!["--check"]] {
        let o = catalog(&repo, &extra);
        assert_eq!(code(&o), 1, "{extra:?}: {o:?}");
        assert_eq!(last_line(&o), "kb: partial docs=0 examined=1 errors=1");
        assert_eq!(read(&readme(&repo)), before, "{extra:?}");
    }
}

#[test]
fn file_names_and_titles_cannot_break_the_link_or_the_row() {
    let doc = titled("[x] | y");
    let repo = tree("odd-name", EMPTY_BLOCK, &[("a b (1).md", doc.as_str())]);
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    let written = read(&readme(&repo));
    assert!(
        written.contains(r"| [\[x\] \| y](a%20b%20%281%29.md) | S. |  |"),
        "{written}"
    );
}

#[test]
fn titles_are_escaped_only_where_markdown_needs_it() {
    let trailing = titled(r"Paths end in \");
    let escaped = titled(r"Already \] escaped");
    let code_span = titled("The `[kb]` tag [x]");
    let repo = tree(
        "titles",
        EMPTY_BLOCK,
        &[
            ("trailing.md", trailing.as_str()),
            ("escaped.md", escaped.as_str()),
            ("span.md", code_span.as_str()),
        ],
    );
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    let written = read(&readme(&repo));
    for link in [
        r"[Paths end in \\](trailing.md)",
        r"[Already \] escaped](escaped.md)",
        r"[The `[kb]` tag \[x\]](span.md)",
    ] {
        assert!(written.contains(link), "missing {link}: {written}");
    }
}

#[test]
fn keywords_that_are_not_a_list_are_a_finding() {
    let repo = tree(
        "keywords",
        EMPTY_BLOCK,
        &[
            ("good.md", "---\ntitle: G\nsummary: S.\n---\n"),
            (
                "map.md",
                "---\ntitle: M\nsummary: S.\nkeywords: {a: 1}\n---\n",
            ),
            (
                "scalar.md",
                "---\ntitle: C\nsummary: S.\nkeywords: \"a, b\"\n---\n",
            ),
        ],
    );
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    let out = stdout(&o);
    for file in ["map.md", "scalar.md"] {
        let finding = format!("error: docs/{file}:4: [frontmatter] ");
        assert!(out.contains(&finding), "{out}");
    }
    assert_eq!(last_line(&o), "kb: partial docs=1 examined=3 errors=2");
}

#[test]
fn a_target_with_a_byte_order_mark_keeps_it() {
    let before = format!("\u{feff}{EMPTY_BLOCK}");
    let doc = titled("T");
    let repo = tree("bom", &before, &[("a.md", doc.as_str())]);
    let o = catalog(&repo, &[]);
    assert_eq!(code(&o), 0, "{o:?}");
    let written = read(&readme(&repo));
    assert!(
        written.starts_with("\u{feff}<!-- kb:catalog:start -->\n"),
        "{written}"
    );
    assert!(written.contains("[T](a.md)"), "{written}");
    assert_eq!(code(&catalog(&repo, &["--check"])), 0);
}
