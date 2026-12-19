//! Black-box tests of `xtask kb build` / `xtask kb check` against fixture trees.
//!
//! Every fixture is a tiny repository (`docs/kb/` plus its own `src/*.rs`), so
//! `--repo-root` points at the fixture and `verified_by` paths resolve inside it.

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

fn xtask(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .output()
        .expect("spawn xtask")
}

/// `kb <verb>` over a fixture repository, with extra arguments.
fn kb(verb: &str, repo: &Path, extra: &[&str]) -> Output {
    let root = repo.join("docs").join("kb");
    let mut args = vec![
        "kb".to_string(),
        verb.to_string(),
        "--root".to_string(),
        root.display().to_string(),
        "--repo-root".to_string(),
        repo.display().to_string(),
    ];
    args.extend(extra.iter().map(ToString::to_string));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    xtask(&refs)
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).expect("utf-8 stdout")
}

fn code(o: &Output) -> i32 {
    o.status
        .code()
        .unwrap_or_else(|| panic!("xtask was killed by a signal (panic abort?): {o:?}"))
}

/// `kb check --format json` parsed.
fn check_json(repo: &Path) -> (Value, i32) {
    let o = kb("check", repo, &["--format", "json"]);
    let c = code(&o);
    let v: Value = serde_json::from_str(&stdout(&o))
        .unwrap_or_else(|e| panic!("stdout is not JSON ({e}): {}", stdout(&o)));
    (v, c)
}

/// (level, rule, file, line) of every finding, in output order.
fn findings(v: &Value) -> Vec<(String, String, String, u64)> {
    v["findings"]
        .as_array()
        .expect("findings array")
        .iter()
        .map(|f| {
            (
                f["level"].as_str().unwrap().to_string(),
                f["rule"].as_str().unwrap().to_string(),
                f["file"].as_str().unwrap().to_string(),
                f["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

fn expect(rows: &[(&str, &str, &str, u64)]) -> Vec<(String, String, String, u64)> {
    let mut v: Vec<_> = rows
        .iter()
        .map(|(l, r, f, n)| (l.to_string(), r.to_string(), f.to_string(), *n))
        .collect();
    // Output order: by file, line, rule.
    v.sort_by(|a, b| (&a.2, a.3, &a.1).cmp(&(&b.2, b.3, &b.1)));
    v
}

fn build_to(repo: &Path, out: &Path) -> Output {
    kb("build", repo, &["--out", &out.display().to_string()])
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("xtask-kb-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// ---------------------------------------------------------------- ok tree

#[test]
fn ok_tree_has_no_findings_and_skips_templates_readme_schema_migration() {
    let (v, c) = check_json(&fixture("ok"));
    assert_eq!(c, 0);
    assert_eq!(v["status"], "ok");
    // Five nodes. The five `_templates/*.md` (ids like `concept/<kebab-slug>`), the
    // root README, `_schema/NOTE.md` and `_migration/SCHEMA.md` are not nodes.
    assert_eq!(v["summary"]["nodes"], 5, "{v}");
    assert_eq!(v["summary"]["errors"], 0, "{v}");
    assert_eq!(v["summary"]["warnings"], 0, "{v}");
    assert_eq!(findings(&v), vec![], "{v}");
}

#[test]
fn ok_tree_text_summary_line_is_last_and_exact() {
    let o = kb("check", &fixture("ok"), &["--format", "text"]);
    assert_eq!(code(&o), 0);
    let out = stdout(&o);
    let last = out.lines().last().unwrap();
    assert_eq!(last, "kb: ok nodes=5 edges=17 errors=0 warnings=0", "{out}");
}

#[test]
fn ok_tree_graph_has_exactly_the_expected_nodes_and_edges() {
    let dir = scratch("graph");
    let out = dir.join("kb.json");
    let o = build_to(&fixture("ok"), &out);
    assert_eq!(code(&o), 0, "{o:?}");
    let g: Value = serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(g["schema_version"], 1);
    assert!(g.get("schema").is_none(), "`schema` was renamed");
    assert_eq!(g["status"], "ok");
    assert_eq!(
        g["counts"],
        json!({"nodes": 5, "edges": 17, "excluded": 0, "errors": 0, "warnings": 0})
    );
    assert_eq!(g["excluded"], json!([]));
    // Edge endpoints outside `nodes[]`: sorted, deduplicated external refs.
    assert_eq!(
        g["external"],
        json!([
            "code:src/",
            "code:src/lib.rs",
            "test:src/lib.rs::test_beta_again",
            "test:src/lib.rs::test_beta_holds"
        ])
    );
    // `schema_version` is the first key of the file.
    assert!(fs::read_to_string(&out)
        .unwrap()
        .starts_with("{\n  \"schema_version\": 1,\n  \"status\": \"ok\","));

    let ids: Vec<&str> = g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "concept/alpha",
            "contract/delta",
            "decision/gamma",
            "guide/howto",
            "invariant/beta"
        ]
    );
    let beta = &g["nodes"][4];
    assert_eq!(beta["path"], "docs/kb/invariant/beta.md");
    assert_eq!(beta["type"], "invariant");
    assert_eq!(beta["aliases"], json!(["SPEC-02/R1"]));
    assert_eq!(g["nodes"][1]["gap"], true, "delta has a `gap:` line");
    assert_eq!(beta["gap"], false);

    let e = |from: &str, kind: &str, to: &str, file: &str, line: u64, prov: &str| {
        json!({"from": from, "kind": kind, "to": to, "file": file,
               "line": line, "provenance": prov})
    };
    let (alpha, beta_f, delta, gamma, howto) = (
        "docs/kb/concept/alpha.md",
        "docs/kb/invariant/beta.md",
        "docs/kb/contract/delta.md",
        "docs/kb/decision/gamma.md",
        "docs/kb/guide/howto.md",
    );
    let expected = json!([
        e(
            "code:src/",
            "implements",
            "concept/alpha",
            alpha,
            6,
            "declared"
        ),
        e(
            "code:src/lib.rs",
            "implements",
            "contract/delta",
            delta,
            6,
            "declared"
        ),
        e(
            "code:src/lib.rs",
            "implements",
            "invariant/beta",
            beta_f,
            6,
            "declared"
        ),
        e(
            "concept/alpha",
            "links_to",
            "contract/delta",
            alpha,
            13,
            "extracted"
        ),
        e(
            "concept/alpha",
            "links_to",
            "decision/gamma",
            alpha,
            12,
            "extracted"
        ),
        e(
            "concept/alpha",
            "links_to",
            "invariant/beta",
            alpha,
            12,
            "extracted"
        ),
        e(
            "contract/delta",
            "depends_on",
            "invariant/beta",
            delta,
            8,
            "declared"
        ),
        e(
            "contract/delta",
            "links_to",
            "invariant/beta",
            delta,
            12,
            "extracted"
        ),
        e(
            "decision/gamma",
            "depends_on",
            "concept/alpha",
            gamma,
            8,
            "declared"
        ),
        e(
            "decision/gamma",
            "links_to",
            "concept/alpha",
            gamma,
            12,
            "extracted"
        ),
        // `[[SPEC-01/T1]]` is an alias of concept/alpha and resolves to it.
        e(
            "guide/howto",
            "links_to",
            "concept/alpha",
            howto,
            12,
            "extracted"
        ),
        e(
            "guide/howto",
            "links_to",
            "contract/delta",
            howto,
            12,
            "extracted"
        ),
        // Line 15 (code span) and line 17 (fence) produce no edge; line 20 does.
        e(
            "guide/howto",
            "links_to",
            "decision/gamma",
            howto,
            20,
            "extracted"
        ),
        e(
            "invariant/beta",
            "depends_on",
            "concept/alpha",
            beta_f,
            11,
            "declared"
        ),
        e(
            "invariant/beta",
            "links_to",
            "concept/alpha",
            beta_f,
            15,
            "extracted"
        ),
        e(
            "test:src/lib.rs::test_beta_again",
            "verifies",
            "invariant/beta",
            beta_f,
            9,
            "declared"
        ),
        e(
            "test:src/lib.rs::test_beta_holds",
            "verifies",
            "invariant/beta",
            beta_f,
            8,
            "declared"
        ),
    ]);
    assert_eq!(g["edges"], expected);
}

#[test]
fn ok_tree_kb_json_is_byte_identical_across_runs_and_matches_golden() {
    let dir = scratch("determinism");
    let (a, b) = (dir.join("a.json"), dir.join("b.json"));
    assert_eq!(code(&build_to(&fixture("ok"), &a)), 0);
    assert_eq!(code(&build_to(&fixture("ok"), &b)), 0);
    let (ba, bb) = (fs::read(&a).unwrap(), fs::read(&b).unwrap());
    assert_eq!(ba, bb, "two runs differ");
    let golden = fs::read(fixture("ok").join("expected-kb.json")).expect("golden file");
    assert_eq!(
        String::from_utf8_lossy(&ba),
        String::from_utf8_lossy(&golden),
        "kb.json differs from xtask/tests/fixtures/ok/expected-kb.json"
    );
    assert!(ba.ends_with(b"\n"));
    assert!(
        !String::from_utf8_lossy(&ba).contains("/home/"),
        "no machine paths"
    );
}

#[test]
fn json_check_output_is_deterministic_too() {
    let a = kb("check", &fixture("broken"), &["--format", "json"]);
    let b = kb("check", &fixture("broken"), &["--format", "json"]);
    assert!(!a.stdout.is_empty());
    assert_eq!(a.stdout, b.stdout);
}

// ------------------------------------------------------------- broken tree

#[test]
fn broken_tree_reports_one_finding_per_rule_with_file_and_line() {
    let (v, c) = check_json(&fixture("broken"));
    assert_eq!(c, 0, "report mode exits 0 even with errors");
    assert_eq!(v["status"], "partial", "excluded nodes and errors: not ok");
    let k = "docs/kb/";
    let want = expect(&[
        ("error", "schema", &format!("{k}concept/bad-yaml.md"), 4),
        ("error", "schema", &format!("{k}concept/bad-status.md"), 9),
        // Missing `id`: a missing field points at line 1.
        ("error", "schema", &format!("{k}concept/no-id.md"), 1),
        (
            "error",
            "id-path-mismatch",
            &format!("{k}concept/wrong-id.md"),
            2,
        ),
        (
            "error",
            "id-path-mismatch",
            &format!("{k}concept/copy.md"),
            2,
        ),
        ("error", "duplicate-id", &format!("{k}concept/copy.md"), 2),
        (
            "error",
            "dangling-depends-on",
            &format!("{k}concept/dangling-dep.md"),
            10,
        ),
        // Fence (line 17) and code span (line 14) are skipped; only the real link counts.
        (
            "error",
            "dangling-link",
            &format!("{k}concept/dangling-dep.md"),
            14,
        ),
        (
            "error",
            "alias-collision",
            &format!("{k}concept/alias-b.md"),
            5,
        ),
        (
            "error",
            "verified-by-missing-fn",
            &format!("{k}invariant/missing-fn.md"),
            9,
        ),
        (
            "error",
            "verified-by-missing-fn",
            &format!("{k}invariant/missing-fn.md"),
            10,
        ),
        (
            "error",
            "empty-verified-by-without-gap",
            &format!("{k}contract/nogap.md"),
            7,
        ),
        (
            "error",
            "empty-verified-by-without-gap",
            &format!("{k}invariant/indented-gap.md"),
            7,
        ),
        ("warning", "orphan", &format!("{k}concept/lonely.md"), 1),
    ]);
    assert_eq!(findings(&v), want, "{v}");
    // Invalid nodes are excluded from the graph: 8 valid nodes remain.
    assert_eq!(v["summary"]["nodes"], 8);
    assert_eq!(v["summary"]["errors"], 13);
    assert_eq!(v["summary"]["warnings"], 1);
    assert_eq!(v["summary"]["edges"], 9);
}

#[test]
fn broken_tree_exit_codes_report_0_strict_1() {
    let repo = fixture("broken");
    assert_eq!(code(&kb("check", &repo, &[])), 0);
    assert_eq!(code(&kb("check", &repo, &["--strict"])), 1);
    assert_eq!(
        code(&kb("check", &repo, &["--strict", "--format", "json"])),
        1
    );
    assert_eq!(code(&kb("check", &fixture("ok"), &["--strict"])), 0);
}

#[test]
fn warnings_alone_do_not_fail_strict() {
    // The `ok` tree plus a lonely node would only add a warning; use a runtime tree.
    let dir = scratch("warnonly");
    fs::create_dir_all(dir.join("docs/kb/concept")).unwrap();
    fs::write(
        dir.join("docs/kb/concept/solo.md"),
        "---\nid: concept/solo\ntype: concept\ntitle: Solo\naliases: []\nmodules: []\n\
         verified_by: []\ndepends_on: []\nstatus: current\n---\n\nAlone.\n",
    )
    .unwrap();
    let (v, c) = check_json(&dir);
    assert_eq!(c, 0);
    assert_eq!(v["summary"]["warnings"], 1);
    assert_eq!(v["status"], "ok", "warnings alone keep the graph `ok`");
    assert_eq!(code(&kb("check", &dir, &["--strict"])), 0);
}

#[test]
fn broken_tree_build_excludes_invalid_nodes_and_still_writes_kb_json() {
    let dir = scratch("broken-build");
    let out = dir.join("nested").join("kb.json");
    let o = build_to(&fixture("broken"), &out);
    assert_eq!(code(&o), 0, "{o:?}");
    let g: Value = serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
    let ids: Vec<&str> = g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        [
            "concept/alias-a",
            "concept/alias-b",
            "concept/dangling-dep",
            "concept/lonely",
            "concept/orig",
            "contract/nogap",
            "invariant/indented-gap",
            "invariant/missing-fn"
        ]
    );
    // Dangling edges are findings, not edges.
    let edges = g["edges"].as_array().unwrap();
    assert!(edges.iter().all(|e| e["to"] != "concept/missing-dep"));
    assert_eq!(edges.len(), 9);
    assert!(stdout(&o)
        .lines()
        .last()
        .unwrap()
        .starts_with("kb: partial nodes=8 edges=9 errors=13"));

    // The graph says it is partial and names what was left out.
    assert_eq!(g["schema_version"], 1);
    assert_eq!(g["status"], "partial");
    assert_eq!(
        g["counts"],
        json!({"nodes": 8, "edges": 9, "excluded": 5, "errors": 13, "warnings": 1})
    );
    let k = "docs/kb/concept/";
    assert_eq!(
        g["excluded"],
        json!([
            {"path": format!("{k}bad-status.md"), "reason": "schema"},
            {"path": format!("{k}bad-yaml.md"), "reason": "schema"},
            {"path": format!("{k}copy.md"), "reason": "duplicate-id,id-path-mismatch"},
            {"path": format!("{k}no-id.md"), "reason": "schema"},
            {"path": format!("{k}wrong-id.md"), "reason": "id-path-mismatch"},
        ])
    );
    assert_eq!(
        g["external"],
        json!([
            "test:src/gone.rs::test_x",
            "test:src/lib.rs::test_absent",
            "test:src/lib.rs::test_present"
        ])
    );
}

/// Every node field that mirrors an edge kind agrees with `edges`: a consumer can
/// read either. `depends_on` lists resolved dependencies only (dangling ones are findings).
fn assert_nodes_agree_with_edges(g: &Value) {
    let edges = g["edges"].as_array().unwrap();
    for n in g["nodes"].as_array().unwrap() {
        let id = n["id"].as_str().unwrap();
        let strs = |v: &Value| -> Vec<String> {
            let mut s: Vec<String> = v
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_str().unwrap().to_string())
                .collect();
            s.sort();
            s
        };
        let from_edges = |kind: &str, strip: &str| -> Vec<String> {
            let mut s: Vec<String> = edges
                .iter()
                .filter(|e| e["kind"] == kind)
                .filter(|e| {
                    if kind == "depends_on" {
                        e["from"] == id
                    } else {
                        e["to"] == id
                    }
                })
                .map(|e| {
                    let end = if kind == "depends_on" { "to" } else { "from" };
                    e[end]
                        .as_str()
                        .unwrap()
                        .trim_start_matches(strip)
                        .to_string()
                })
                .collect();
            s.sort();
            s.dedup();
            s
        };
        assert_eq!(strs(&n["depends_on"]), from_edges("depends_on", ""), "{id}");
        assert_eq!(
            strs(&n["verified_by"]),
            from_edges("verifies", "test:"),
            "{id}"
        );
        assert_eq!(
            strs(&n["modules"]),
            from_edges("implements", "code:"),
            "{id}"
        );
    }
}

#[test]
fn node_fields_agree_with_edges_in_the_ok_and_the_broken_graph() {
    let dir = scratch("agree");
    for fx in ["ok", "broken"] {
        let out = dir.join(format!("{fx}.json"));
        assert_eq!(code(&build_to(&fixture(fx), &out)), 0);
        let g: Value = serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
        assert_nodes_agree_with_edges(&g);
    }
    // concept/dangling-dep declares `depends_on: [concept/orig, concept/missing-dep]`:
    // the dangling id is a finding, so the node lists only what the edges say.
    let g: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("broken.json")).unwrap()).unwrap();
    let n = g["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["id"] == "concept/dangling-dep")
        .unwrap();
    assert_eq!(n["depends_on"], json!(["concept/orig"]));
}

#[test]
fn tool_failure_overwrites_a_stale_kb_json_with_status_error() {
    let dir = scratch("stale");
    let out = dir.join("kb.json");
    assert_eq!(code(&build_to(&fixture("ok"), &out)), 0);
    assert!(fs::read_to_string(&out).unwrap().contains("\"ok\""));
    // `--root` is a file: tool failure (exit 2). The old graph must not keep saying `ok`.
    let file = fixture("ok").join("src").join("lib.rs");
    let o = xtask(&[
        "kb",
        "build",
        "--root",
        &file.display().to_string(),
        "--repo-root",
        &fixture("ok").display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(code(&o), 2);
    let g: Value = serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(g["schema_version"], 1);
    assert_eq!(g["status"], "error");
    assert!(g["error"].as_str().unwrap().contains("not a directory"));
    assert_eq!(g["nodes"], json!([]));
    assert_eq!(g["counts"]["nodes"], 0);
}

#[test]
fn readme_documents_the_kb_json_contract() {
    let readme = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
        .expect("xtask/README.md");
    assert!(readme.contains("## kb.json contract"));
    for word in [
        "schema_version",
        "partial",
        "excluded",
        "external",
        "counts",
        "test:",
        "code:",
        "provenance",
        "declared",
        "extracted",
    ] {
        assert!(readme.contains(word), "README does not mention `{word}`");
    }
}

#[test]
fn json_finding_has_exactly_the_documented_keys() {
    let (v, _) = check_json(&fixture("broken"));
    let f = v["findings"][0].as_object().unwrap();
    let mut keys: Vec<&str> = f.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["file", "level", "line", "message", "rule"]);
    assert!(f["line"].is_u64());
    assert!(!f["message"].as_str().unwrap().is_empty());
}

#[test]
fn text_findings_are_file_line_rule_message_lines() {
    let o = kb("check", &fixture("broken"), &["--format", "text"]);
    let out = stdout(&o);
    assert!(
        out.lines()
            .any(|l| l.starts_with("error: docs/kb/concept/dangling-dep.md:14: [dangling-link] ")),
        "{out}"
    );
    assert!(
        out.lines()
            .any(|l| l.starts_with("warning: docs/kb/concept/lonely.md:1: [orphan] ")),
        "{out}"
    );
}

// ------------------------------------------------------------------ ledger

#[test]
fn ledger_rules_report_each_violation_with_its_line() {
    let (v, c) = check_json(&fixture("broken-ledger"));
    assert_eq!(c, 0);
    // No node excluded, but errors exist: the graph is `partial`, not `ok`.
    assert_eq!(v["status"], "partial");
    let l = "docs/kb/_migration/ledger.csv";
    let a = "docs/kb/concept/a.md";
    let want = expect(&[
        ("error", "ledger-fate", l, 3),
        ("error", "ledger-reason", l, 4),
        ("error", "ledger-reason", l, 5),
        ("error", "ledger-target", l, 6),
        ("error", "ledger-target", l, 7),
        ("error", "ledger-target", l, 8),
        ("error", "ledger-columns", l, 9),
        ("error", "ledger-duplicate", l, 10),
        // alias R5 -> row target is another node; R7 -> fate dropped; R99 -> no row.
        ("error", "ledger-alias", a, 7),
        ("error", "ledger-alias", a, 8),
        ("error", "ledger-alias", a, 9),
    ]);
    assert_eq!(findings(&v), want, "{v}");
}

#[test]
fn ledger_header_mismatch_is_one_finding_and_rows_are_not_checked() {
    let (v, c) = check_json(&fixture("broken-ledger-header"));
    assert_eq!(c, 0);
    assert_eq!(
        findings(&v),
        expect(&[("error", "ledger-header", "docs/kb/_migration/ledger.csv", 1)]),
        "{v}"
    );
}

#[test]
fn ok_ledger_with_test_fate_requires_the_test_in_verified_by() {
    // The ok tree's SPEC-02/R1 row is `test` -> test_beta_again, listed by invariant/beta.
    let (v, _) = check_json(&fixture("ok"));
    assert_eq!(v["summary"]["errors"], 0);
}

// --------------------------------------------------------------- templates

#[test]
fn templates_are_validated_but_never_counted_as_nodes() {
    let (v, c) = check_json(&fixture("broken-template"));
    assert_eq!(c, 0);
    let t = "docs/kb/_templates/";
    assert_eq!(
        findings(&v),
        expect(&[
            ("error", "template", &format!("{t}concept.md"), 3),
            ("error", "template", &format!("{t}guide.md"), 2),
        ]),
        "{v}"
    );
    assert_eq!(v["summary"]["nodes"], 2);
}

// ------------------------------------------------------------------- empty

#[test]
fn root_with_no_nodes_is_empty_not_ok() {
    let (v, c) = check_json(&fixture("empty"));
    assert_eq!(c, 0);
    assert_eq!(v["status"], "empty");
    assert_eq!(v["summary"]["nodes"], 0);
    let o = kb("check", &fixture("empty"), &[]);
    assert_eq!(code(&o), 0);
    assert_eq!(
        stdout(&o).lines().last().unwrap(),
        "kb: empty nodes=0 edges=0 errors=0 warnings=0"
    );
}

#[test]
fn missing_root_is_empty_exit_0_and_build_writes_an_empty_graph() {
    let dir = scratch("missing-root");
    let out = dir.join("kb.json");
    let o = xtask(&[
        "kb",
        "build",
        "--root",
        &dir.join("docs/kb").display().to_string(),
        "--repo-root",
        &dir.display().to_string(),
        "--out",
        &out.display().to_string(),
    ]);
    assert_eq!(code(&o), 0, "{o:?}");
    let g: Value = serde_json::from_str(&fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(
        g,
        json!({
            "schema_version": 1,
            "status": "empty",
            "counts": {"nodes": 0, "edges": 0, "excluded": 0, "errors": 0, "warnings": 0},
            "excluded": [],
            "nodes": [],
            "edges": [],
            "external": []
        })
    );
    assert_eq!(
        stdout(&o).lines().last().unwrap(),
        "kb: empty nodes=0 edges=0 errors=0 warnings=0"
    );
}

// --------------------------------------------------------------- malformed

#[test]
fn malformed_nodes_become_schema_findings_and_never_panic() {
    let cases: &[(&str, &[u8])] = &[
        ("empty-file", b""),
        (
            "no-frontmatter",
            b"# Just a heading\n\nNo frontmatter at all.\n",
        ),
        (
            "unterminated",
            b"---\nid: concept/unterminated\ntype: concept\n",
        ),
        ("list-not-map", b"---\n- a\n- b\n---\nbody\n"),
        ("scalar", b"---\njust text\n---\nbody\n"),
        ("empty-frontmatter", b"---\n---\nbody\n"),
        ("not-utf8", b"---\nid: concept/x\xff\xfe\n---\n"),
        (
            "tab-indent",
            b"---\nid: concept/tab\naliases:\n\t- x\n---\n",
        ),
        ("deep-garbage", b"---\n[[[[{{{{ : : :\n}}}}\n---\n"),
        (
            "crlf",
            b"---\r\nid: concept/crlf\r\ntype: concept\r\n---\r\nbody\r\n",
        ),
        (
            "wrong-types",
            b"---\nid: 7\ntype: [a]\ntitle: {}\naliases: x\n---\n",
        ),
    ];
    for (name, bytes) in cases {
        let dir = scratch(&format!("mal-{name}"));
        fs::create_dir_all(dir.join("docs/kb/concept")).unwrap();
        fs::write(dir.join("docs/kb/concept/bad.md"), bytes).unwrap();
        let (v, c) = check_json(&dir);
        assert_eq!(c, 0, "{name}: {v}");
        let f = findings(&v);
        assert!(!f.is_empty(), "{name}: expected a finding, got none");
        assert!(
            f.iter()
                .all(|x| x.2 == "docs/kb/concept/bad.md" && x.3 >= 1),
            "{name}: {f:?}"
        );
        assert!(f.iter().any(|x| x.1 == "schema"), "{name}: {f:?}");
        assert_eq!(
            v["summary"]["nodes"], 0,
            "{name}: invalid node must be excluded"
        );
        // Nothing valid but something rejected: `partial` (never `ok`, and not `empty`).
        assert_eq!(v["status"], "partial", "{name}");
        assert_eq!(code(&kb("check", &dir, &["--strict"])), 1, "{name}");
    }
}

// ------------------------------------------------------------- tool errors

#[test]
fn usage_errors_and_unreadable_roots_exit_2() {
    assert_eq!(code(&xtask(&[])), 2);
    assert_eq!(code(&xtask(&["kb"])), 2);
    assert_eq!(code(&xtask(&["kb", "frobnicate"])), 2);
    assert_eq!(code(&xtask(&["nonsense"])), 2);
    assert_eq!(code(&kb("check", &fixture("ok"), &["--format", "yaml"])), 2);
    assert_eq!(code(&kb("check", &fixture("ok"), &["--no-such-flag"])), 2);
    // `--root` pointing at a file is a tool failure, not an empty KB.
    let file = fixture("ok").join("src").join("lib.rs");
    let o = xtask(&[
        "kb",
        "check",
        "--root",
        &file.display().to_string(),
        "--repo-root",
        &fixture("ok").display().to_string(),
    ]);
    assert_eq!(code(&o), 2);
    assert!(String::from_utf8_lossy(&o.stderr).contains("kb:"), "{o:?}");
}
