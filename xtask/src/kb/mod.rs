//! The knowledge-base graph builder and checker (K1, M1).
//!
//! `analyze` reads the nodes under a KB root, validates them (frontmatter
//! against `docs/kb/_schema/node.schema.json`, then the cross-file rules),
//! and returns the graph plus the findings. `build` writes the graph as
//! `kb.json`; `check` prints the findings. Both are report-only: findings
//! never change the exit code unless `--strict` asks for it.
//!
//! Determinism: no clocks, no network, sorted traversal, sorted output, so the
//! same tree gives the same bytes. Tools report a status (`ok` / `empty`),
//! never an empty graph as `ok`.

pub mod catalog;
mod frontmatter;
mod ledger;
mod links;

use frontmatter::{LineIndex, SplitError};
use serde::Serialize;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

const SCHEMA_JSON: &str = include_str!("../../../docs/kb/_schema/node.schema.json");
const TYPES: [&str; 5] = ["concept", "contract", "invariant", "decision", "guide"];
/// Directories directly under the root that hold no nodes.
const NON_NODE_DIRS: [&str; 3] = ["_templates", "_migration", "_schema"];
const FIELDS: [&str; 8] = [
    "id",
    "type",
    "title",
    "aliases",
    "modules",
    "verified_by",
    "depends_on",
    "status",
];

// ------------------------------------------------------------------ types

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
}

impl Level {
    fn word(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub level: Level,
    pub rule: &'static str,
    pub file: String,
    pub line: usize,
    pub message: String,
}

impl Finding {
    pub fn error(rule: &'static str, file: &str, line: usize, message: String) -> Self {
        Self {
            level: Level::Error,
            rule,
            file: file.to_string(),
            line,
            message,
        }
    }

    fn warning(rule: &'static str, file: &str, line: usize, message: String) -> Self {
        Self {
            level: Level::Warning,
            ..Self::error(rule, file, line, message)
        }
    }

    fn sort_key(&self) -> (&str, usize, &str, Level, &str) {
        (&self.file, self.line, self.rule, self.level, &self.message)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Every file under the root is a valid node and no finding is an error.
    Ok,
    /// Some node was excluded or some error finding exists: the graph is incomplete or doubtful.
    Partial,
    /// No node file under the root (missing root, only templates/README).
    Empty,
    /// The tool failed (exit 2), written to `kb.json` as a marker; for the
    /// catalog, the target file has broken markers.
    Error,
    /// `kb catalog --check`: the file differs from the generated catalog.
    Stale,
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Partial => "partial",
            Status::Empty => "empty",
            Status::Error => "error",
            Status::Stale => "stale",
        }
    }
}

/// `{from, kind, to, file, line, provenance}`. Field order is the sort order.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Edge {
    pub from: String,
    pub kind: &'static str,
    pub to: String,
    pub file: String,
    pub line: usize,
    pub provenance: &'static str,
}

#[derive(Serialize)]
pub struct NodeOut {
    pub id: String,
    #[serde(rename = "type")]
    pub ty: String,
    pub title: String,
    pub path: String,
    pub aliases: Vec<String>,
    pub modules: Vec<String>,
    pub verified_by: Vec<String>,
    pub depends_on: Vec<String>,
    pub status: String,
    pub gap: bool,
}

#[derive(Serialize, Default)]
pub struct Counts {
    pub nodes: usize,
    pub edges: usize,
    pub excluded: usize,
    pub errors: usize,
    pub warnings: usize,
}

/// A node file left out of the graph, and the rules that rejected it
/// (sorted, comma separated, e.g. `duplicate-id,id-path-mismatch`).
#[derive(Serialize)]
pub struct Excluded {
    pub path: String,
    pub reason: String,
}

/// The contract with the external graph tool; see `xtask/README.md`.
#[derive(Serialize)]
pub struct Graph {
    pub schema_version: u32,
    pub status: Status,
    pub counts: Counts,
    pub excluded: Vec<Excluded>,
    pub nodes: Vec<NodeOut>,
    pub edges: Vec<Edge>,
    /// Edge endpoints that are not in `nodes` (`test:...`, `code:...`), sorted, unique.
    pub external: Vec<String>,
    /// Only with status `error`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

const SCHEMA_VERSION: u32 = 1;

impl Graph {
    fn empty(status: Status) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            status,
            counts: Counts::default(),
            excluded: vec![],
            nodes: vec![],
            edges: vec![],
            external: vec![],
            error: None,
        }
    }
}

/// `kb.json` content for a tool failure, so an older graph never keeps saying `ok`.
pub fn render_error_graph(message: &str) -> Result<String, String> {
    let mut g = Graph::empty(Status::Error);
    g.error = Some(message.lines().next().unwrap_or("").to_string());
    pretty(&g)
}

fn pretty<T: Serialize>(v: &T) -> Result<String, String> {
    serde_json::to_string_pretty(v)
        .map(|mut s| {
            s.push('\n');
            s
        })
        .map_err(|e| format!("cannot serialize: {e}"))
}

pub struct Analysis {
    pub graph: Graph,
    pub findings: Vec<Finding>,
    pub note: Option<String>,
}

impl Analysis {
    pub fn errors(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.level == Level::Error)
            .count()
    }

    pub fn warnings(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.level == Level::Warning)
            .count()
    }

    /// `kb: <status> nodes=<n> edges=<m> errors=<e> warnings=<w>`
    pub fn summary_line(&self) -> String {
        format!(
            "kb: {} nodes={} edges={} errors={} warnings={}",
            self.graph.status.word(),
            self.graph.nodes.len(),
            self.graph.edges.len(),
            self.errors(),
            self.warnings()
        )
    }
}

/// A node that passed the schema; the cross-file rules run on these.
pub struct Node {
    pub id: String,
    pub ty: String,
    pub title: String,
    pub status: String,
    /// Display path (relative to the repository root when the root is inside it).
    pub file: String,
    /// Path under the KB root without `.md`.
    pub path_id: String,
    pub aliases: Vec<String>,
    pub modules: Vec<String>,
    pub verified_by: Vec<String>,
    pub depends_on: Vec<String>,
    pub gap: bool,
    pub index: LineIndex,
    pub body: String,
    pub body_first_line: usize,
}

/// Paths under the repository root, with a cache of the files read.
pub struct Repo {
    root: PathBuf,
    cache: RefCell<BTreeMap<String, Option<String>>>,
}

impl Repo {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            cache: RefCell::new(BTreeMap::new()),
        }
    }

    fn resolve(&self, rel: &str) -> Result<PathBuf, String> {
        let p = Path::new(rel.trim_end_matches('/'));
        if rel.is_empty()
            || p.components().any(|c| {
                matches!(
                    c,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(format!(
                "path `{rel}` is not relative to the repository root"
            ));
        }
        Ok(self.root.join(p))
    }

    pub fn path_exists(&self, rel: &str) -> Result<(), String> {
        let p = self.resolve(rel)?;
        if p.exists() {
            Ok(())
        } else {
            Err(format!("path `{rel}` does not exist"))
        }
    }

    /// `path::name`: the file exists and defines `fn name`.
    pub fn test_exists(&self, entry: &str) -> Result<(), String> {
        let Some((path, name)) = entry.rsplit_once("::") else {
            return Err(format!("`{entry}` is not `path::test_name`"));
        };
        let abs = self.resolve(path)?;
        let mut cache = self.cache.borrow_mut();
        let text = cache.entry(path.to_string()).or_insert_with(|| {
            fs::read(&abs)
                .ok()
                .map(|b| String::from_utf8_lossy(&b).into_owned())
        });
        match text {
            None => Err(format!("file `{path}` does not exist")),
            Some(t) if defines_fn(t, name) => Ok(()),
            Some(_) => Err(format!("`{path}` has no `fn {name}`")),
        }
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// True when `text` contains `fn <name>` as whole words.
fn defines_fn(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = &text[..at];
        let after = &text[at + name.len()..];
        if after.chars().next().is_some_and(is_ident) {
            return false;
        }
        let trimmed = before.trim_end();
        if trimmed.len() == before.len() {
            return false; // no whitespace between `fn` and the name
        }
        trimmed
            .strip_suffix("fn")
            .is_some_and(|b| !b.chars().next_back().is_some_and(is_ident))
    })
}

// ---------------------------------------------------------------- reading

fn to_slash(p: &Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Sorted `.md` files below `dir`, as paths relative to it (`/` separated).
/// `skip_top` names directories and files skipped at the top level only.
fn md_files(dir: &Path, skip_dirs: &[&str], skip_files: &[&str]) -> Result<Vec<String>, String> {
    fn walk(
        base: &Path,
        dir: &Path,
        top: bool,
        skip_dirs: &[&str],
        skip_files: &[&str],
        out: &mut Vec<String>,
    ) -> Result<(), String> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .map_err(|e| format!("cannot read directory {}: {e}", dir.display()))?
            .collect::<Result<_, _>>()
            .map_err(|e| format!("cannot read directory {}: {e}", dir.display()))?;
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            let ft = e
                .file_type()
                .map_err(|err| format!("cannot stat {}: {err}", e.path().display()))?;
            if ft.is_dir() {
                if top && skip_dirs.contains(&name.as_str()) {
                    continue;
                }
                walk(base, &e.path(), false, skip_dirs, skip_files, out)?;
            } else if ft.is_file() && name.ends_with(".md") {
                if top && skip_files.contains(&name.as_str()) {
                    continue;
                }
                let rel = e.path().strip_prefix(base).map(to_slash).unwrap_or(name);
                out.push(rel);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(dir, dir, true, skip_dirs, skip_files, &mut out)?;
    out.sort();
    Ok(out)
}

fn display_prefix(root: &Path, repo_root: &Path) -> String {
    match (fs::canonicalize(root), fs::canonicalize(repo_root)) {
        (Ok(r), Ok(g)) => r
            .strip_prefix(&g)
            .map(to_slash)
            .unwrap_or_else(|_| to_slash(root)),
        _ => to_slash(root),
    }
}

fn join_display(prefix: &str, rel: &str) -> String {
    if prefix.is_empty() {
        rel.to_string()
    } else {
        format!("{prefix}/{rel}")
    }
}

fn schema_validator() -> Result<jsonschema::Validator, String> {
    let schema: Value = serde_json::from_str(SCHEMA_JSON)
        .map_err(|e| format!("embedded node.schema.json is not JSON: {e}"))?;
    jsonschema::draft202012::new(&schema)
        .map_err(|e| format!("embedded node.schema.json is not a valid schema: {e}"))
}

fn parse_yaml(fm: &str) -> Result<Value, (String, Option<usize>)> {
    if fm.trim().is_empty() {
        return Ok(Value::Object(serde_json::Map::new()));
    }
    serde_saphyr::from_str::<Value>(fm).map_err(|e| {
        let line = e.location().map(|l| usize::try_from(l.line()).unwrap_or(1));
        (e.to_string(), line)
    })
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Loads one node file. Invalid nodes push findings and return `None`.
fn load_node(
    validator: &jsonschema::Validator,
    path_id: &str,
    file: &str,
    bytes: &[u8],
    findings: &mut Vec<Finding>,
) -> Option<Node> {
    let schema = |line: usize, msg: String| Finding::error("schema", file, line, msg);
    let Ok(text_all) = std::str::from_utf8(bytes) else {
        findings.push(schema(1, "file is not valid UTF-8".into()));
        return None;
    };
    let split = match frontmatter::split(text_all) {
        Ok(s) => s,
        Err(SplitError::Missing) => {
            findings.push(schema(
                1,
                "no frontmatter: the file must start with a `---` line".into(),
            ));
            return None;
        }
        Err(SplitError::Unterminated) => {
            findings.push(schema(
                1,
                "frontmatter is not closed by a `---` line".into(),
            ));
            return None;
        }
    };
    let index = LineIndex::new(split.fm, split.fm_first_line);
    let value = match parse_yaml(split.fm) {
        Ok(v) => v,
        Err((msg, line)) => {
            let line = line.map_or(split.fm_first_line, |l| {
                split.fm_first_line + l.saturating_sub(1)
            });
            findings.push(schema(
                line,
                format!("frontmatter is not valid YAML: {msg}"),
            ));
            return None;
        }
    };
    let mut problems = Vec::new();
    for err in validator.iter_errors(&value) {
        let ptr = err.instance_path().as_str().to_string();
        let mut parts = ptr.split('/').filter(|p| !p.is_empty());
        let key = parts.next();
        let idx = parts.next().and_then(|p| p.parse::<usize>().ok());
        let required = matches!(
            err.kind(),
            jsonschema::error::ValidationErrorKind::Required { .. }
        );
        let line = match (key, idx) {
            _ if required => 1,
            (Some(k), Some(i)) => index.item(k, i).unwrap_or(1),
            (Some(k), None) => index.key(k).unwrap_or(1),
            (None, _) => split.fm_first_line,
        };
        let at = if ptr.is_empty() {
            "frontmatter".to_string()
        } else {
            format!("`{}`", ptr.trim_start_matches('/').replace('/', "."))
        };
        problems.push(schema(line, format!("{at}: {err}")));
    }
    if !problems.is_empty() {
        findings.append(&mut problems);
        return None;
    }
    let gap = split.body.lines().any(|l| l.starts_with("gap:"));
    Some(Node {
        id: text(&value, "id"),
        ty: text(&value, "type"),
        title: text(&value, "title"),
        status: text(&value, "status"),
        file: file.to_string(),
        path_id: path_id.to_string(),
        aliases: strings(&value, "aliases"),
        modules: strings(&value, "modules"),
        verified_by: strings(&value, "verified_by"),
        depends_on: strings(&value, "depends_on"),
        gap,
        index,
        body: split.body.to_string(),
        body_first_line: split.body_first_line,
    })
}

/// `_templates/<type>.md` must be a placeholder node: `id: <type>/<kebab-slug>`
/// and `type: <type>` with every field present. Templates are never nodes.
fn check_template(stem: &str, file: &str, bytes: &[u8], findings: &mut Vec<Finding>) {
    let bad = |line: usize, msg: String| Finding::error("template", file, line, msg);
    let Ok(text_all) = std::str::from_utf8(bytes) else {
        findings.push(bad(1, "file is not valid UTF-8".into()));
        return;
    };
    let Ok(split) = frontmatter::split(text_all) else {
        findings.push(bad(1, "template has no closed frontmatter".into()));
        return;
    };
    let index = LineIndex::new(split.fm, split.fm_first_line);
    let value = match parse_yaml(split.fm) {
        Ok(v) if v.is_object() => v,
        Ok(_) => {
            findings.push(bad(
                split.fm_first_line,
                "frontmatter is not a mapping".into(),
            ));
            return;
        }
        Err((msg, line)) => {
            let line = line.map_or(split.fm_first_line, |l| {
                split.fm_first_line + l.saturating_sub(1)
            });
            findings.push(bad(line, format!("frontmatter is not valid YAML: {msg}")));
            return;
        }
    };
    if !TYPES.contains(&stem) {
        findings.push(bad(
            1,
            format!("`{stem}.md` is not a template of a known type"),
        ));
    }
    for f in FIELDS {
        if value.get(f).is_none() {
            findings.push(bad(1, format!("missing field `{f}`")));
        }
    }
    let line_of = |k: &str| index.key(k).unwrap_or(1);
    let want_id = format!("{stem}/<kebab-slug>");
    if value.get("id").is_some() && value["id"].as_str() != Some(want_id.as_str()) {
        findings.push(bad(
            line_of("id"),
            format!("`id` must be the placeholder `{want_id}`"),
        ));
    }
    if value.get("type").is_some() && value["type"].as_str() != Some(stem) {
        findings.push(bad(
            line_of("type"),
            format!("`type` must be `{stem}` to match the file name"),
        ));
    }
}

// --------------------------------------------------------------- analysis

pub fn analyze(root: &Path, repo_root: &Path) -> Result<Analysis, String> {
    let prefix = display_prefix(root, repo_root);
    let empty = |note: String| Analysis {
        graph: Graph::empty(Status::Empty),
        findings: vec![],
        note: Some(note),
    };
    if !root.exists() {
        return Ok(empty(format!("root `{}` does not exist", to_slash(root))));
    }
    if !root.is_dir() {
        return Err(format!("root `{}` is not a directory", root.display()));
    }
    let validator = schema_validator()?;
    let repo = Repo::new(repo_root);
    let mut findings: Vec<Finding> = Vec::new();

    // Templates: validated, never nodes.
    let tdir = root.join("_templates");
    if tdir.is_dir() {
        for rel in md_files(&tdir, &[], &[])? {
            let stem = rel.trim_end_matches(".md");
            let bytes = fs::read(tdir.join(&rel))
                .map_err(|e| format!("cannot read template {rel}: {e}"))?;
            check_template(
                stem,
                &join_display(&prefix, &format!("_templates/{rel}")),
                &bytes,
                &mut findings,
            );
        }
    }

    // Nodes that pass the schema.
    let mut loaded: Vec<Node> = Vec::new();
    // Node files left out of the graph -> the rules that rejected them.
    let mut excluded: BTreeMap<String, BTreeSet<&'static str>> = BTreeMap::new();
    for rel in md_files(root, &NON_NODE_DIRS, &["README.md"])? {
        let path_id = rel.trim_end_matches(".md").to_string();
        let file = join_display(&prefix, &rel);
        let bytes = fs::read(root.join(&rel)).map_err(|e| format!("cannot read {file}: {e}"))?;
        match load_node(&validator, &path_id, &file, &bytes, &mut findings) {
            Some(n) => loaded.push(n),
            None => {
                excluded.entry(file).or_default().insert("schema");
            }
        }
    }

    // id = path, ids unique.
    let mut bad: BTreeSet<usize> = BTreeSet::new();
    for (i, n) in loaded.iter().enumerate() {
        if n.id != n.path_id {
            bad.insert(i);
            excluded
                .entry(n.file.clone())
                .or_default()
                .insert("id-path-mismatch");
            findings.push(Finding::error(
                "id-path-mismatch",
                &n.file,
                n.index.key("id").unwrap_or(1),
                format!(
                    "id `{}` must equal the path under the root without `.md` (`{}`)",
                    n.id, n.path_id
                ),
            ));
        }
    }
    let mut by_id: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, n) in loaded.iter().enumerate() {
        by_id.entry(&n.id).or_default().push(i);
    }
    for (id, group) in &by_id {
        if group.len() < 2 {
            continue;
        }
        let keep = group
            .iter()
            .copied()
            .find(|&i| loaded[i].path_id == *id)
            .unwrap_or(group[0]);
        for &i in group.iter().filter(|&&i| i != keep) {
            bad.insert(i);
            excluded
                .entry(loaded[i].file.clone())
                .or_default()
                .insert("duplicate-id");
            findings.push(Finding::error(
                "duplicate-id",
                &loaded[i].file,
                loaded[i].index.key("id").unwrap_or(1),
                format!("id `{id}` is already defined by {}", loaded[keep].file),
            ));
        }
    }
    let mut nodes: Vec<Node> = loaded
        .into_iter()
        .enumerate()
        .filter_map(|(i, n)| (!bad.contains(&i)).then_some(n))
        .collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));

    if nodes.is_empty() {
        findings.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        findings.dedup();
        if excluded.is_empty() {
            let mut a = empty("no node under the root".into());
            a.findings = findings;
            return Ok(a);
        }
        return Ok(assemble(vec![], vec![], excluded, findings, None));
    }

    let ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();

    // Aliases: each belongs to exactly one node and is not a node id.
    let mut alias_owner: BTreeMap<&str, &str> = BTreeMap::new();
    for n in &nodes {
        for (i, alias) in n.aliases.iter().enumerate() {
            let line = n.index.item("aliases", i).unwrap_or(1);
            if ids.contains(alias.as_str()) {
                findings.push(Finding::error(
                    "alias-collision",
                    &n.file,
                    line,
                    format!("alias `{alias}` is also a node id"),
                ));
            } else if let Some(owner) = alias_owner.get(alias.as_str()) {
                findings.push(Finding::error(
                    "alias-collision",
                    &n.file,
                    line,
                    format!("alias `{alias}` already belongs to `{owner}`"),
                ));
            } else {
                alias_owner.insert(alias, &n.id);
            }
        }
    }

    // Edges and per-node rules.
    let mut edges: Vec<Edge> = Vec::new();
    for n in &nodes {
        let edge = |from: String,
                    kind: &'static str,
                    to: String,
                    line: usize,
                    provenance: &'static str| Edge {
            from,
            kind,
            to,
            file: n.file.clone(),
            line,
            provenance,
        };
        for (i, dep) in n.depends_on.iter().enumerate() {
            let line = n.index.item("depends_on", i).unwrap_or(1);
            if ids.contains(dep.as_str()) {
                if *dep != n.id {
                    edges.push(edge(
                        n.id.clone(),
                        "depends_on",
                        dep.clone(),
                        line,
                        "declared",
                    ));
                }
            } else {
                findings.push(Finding::error(
                    "dangling-depends-on",
                    &n.file,
                    line,
                    format!("`depends_on` names `{dep}`, which is not a node"),
                ));
            }
        }
        for (i, entry) in n.verified_by.iter().enumerate() {
            let line = n.index.item("verified_by", i).unwrap_or(1);
            if let Err(why) = repo.test_exists(entry) {
                findings.push(Finding::error(
                    "verified-by-missing-fn",
                    &n.file,
                    line,
                    format!("`verified_by` entry `{entry}`: {why}"),
                ));
            }
            edges.push(edge(
                format!("test:{entry}"),
                "verifies",
                n.id.clone(),
                line,
                "declared",
            ));
        }
        for (i, m) in n.modules.iter().enumerate() {
            let line = n.index.item("modules", i).unwrap_or(1);
            edges.push(edge(
                format!("code:{m}"),
                "implements",
                n.id.clone(),
                line,
                "declared",
            ));
        }
        for link in links::scan(&n.body, n.body_first_line) {
            let target = if ids.contains(link.target.as_str()) {
                Some(link.target.clone())
            } else {
                alias_owner
                    .get(link.target.as_str())
                    .map(|s| (*s).to_string())
            };
            match target {
                Some(t) if t != n.id => {
                    edges.push(edge(n.id.clone(), "links_to", t, link.line, "extracted"));
                }
                Some(_) => {}
                None => findings.push(Finding::error(
                    "dangling-link",
                    &n.file,
                    link.line,
                    format!("`[[{}]]` resolves to no node or alias", link.target),
                )),
            }
        }
        if (n.ty == "contract" || n.ty == "invariant") && n.verified_by.is_empty() && !n.gap {
            findings.push(Finding::error(
                "empty-verified-by-without-gap",
                &n.file,
                n.index.key("verified_by").unwrap_or(1),
                format!("a {} with an empty `verified_by` needs a body line starting `gap:` at column 0", n.ty),
            ));
        }
    }
    edges.sort();
    edges.dedup();

    // Orphans: no `depends_on` or `links_to` edge to or from another node.
    let mut connected: BTreeSet<&str> = BTreeSet::new();
    for e in edges
        .iter()
        .filter(|e| e.kind == "depends_on" || e.kind == "links_to")
    {
        connected.insert(&e.from);
        connected.insert(&e.to);
    }
    for n in nodes.iter().filter(|n| !connected.contains(n.id.as_str())) {
        findings.push(Finding::warning(
            "orphan",
            &n.file,
            1,
            format!(
                "`{}` has no `depends_on` or `links_to` edge in or out",
                n.id
            ),
        ));
    }

    // M1: the migration ledger.
    let ledger_path = root.join("_migration").join("ledger.csv");
    if ledger_path.is_file() {
        let file = join_display(&prefix, "_migration/ledger.csv");
        let bytes = fs::read(&ledger_path).map_err(|e| format!("cannot read {file}: {e}"))?;
        match std::str::from_utf8(&bytes) {
            Ok(t) => ledger::check(t, &file, &nodes, &repo, &mut findings),
            Err(_) => findings.push(Finding::error(
                "ledger-header",
                &file,
                1,
                "file is not valid UTF-8".into(),
            )),
        }
    }

    findings.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    findings.dedup();

    // `depends_on` of a node is read back from the edges, so the node field and
    // the edge list cannot disagree (dangling and self ids are findings only).
    let mut resolved: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for e in edges.iter().filter(|e| e.kind == "depends_on") {
        resolved.entry(&e.from).or_default().push(e.to.clone());
    }
    let out_nodes: Vec<NodeOut> = nodes
        .iter()
        .map(|n| NodeOut {
            id: n.id.clone(),
            ty: n.ty.clone(),
            title: n.title.clone(),
            path: n.file.clone(),
            aliases: n.aliases.clone(),
            modules: n.modules.clone(),
            verified_by: n.verified_by.clone(),
            depends_on: resolved.get(n.id.as_str()).cloned().unwrap_or_default(),
            status: n.status.clone(),
            gap: n.gap,
        })
        .collect();
    Ok(assemble(out_nodes, edges, excluded, findings, None))
}

/// Builds the analysis: counts, status, `external` endpoints, sorted `excluded`.
fn assemble(
    nodes: Vec<NodeOut>,
    edges: Vec<Edge>,
    excluded: BTreeMap<String, BTreeSet<&'static str>>,
    findings: Vec<Finding>,
    note: Option<String>,
) -> Analysis {
    let ids: BTreeSet<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
    let external: BTreeSet<String> = edges
        .iter()
        .flat_map(|e| [&e.from, &e.to])
        .filter(|end| !ids.contains(end.as_str()))
        .cloned()
        .collect();
    let excluded: Vec<Excluded> = excluded
        .into_iter()
        .map(|(path, rules)| Excluded {
            path,
            reason: rules.into_iter().collect::<Vec<_>>().join(","),
        })
        .collect();
    let errors = findings.iter().filter(|f| f.level == Level::Error).count();
    let warnings = findings.len() - errors;
    let status = if nodes.is_empty() && excluded.is_empty() {
        Status::Empty
    } else if excluded.is_empty() && errors == 0 {
        Status::Ok
    } else {
        Status::Partial
    };
    let counts = Counts {
        nodes: nodes.len(),
        edges: edges.len(),
        excluded: excluded.len(),
        errors,
        warnings,
    };
    Analysis {
        graph: Graph {
            schema_version: SCHEMA_VERSION,
            status,
            counts,
            excluded,
            nodes,
            edges,
            external: external.into_iter().collect(),
            error: None,
        },
        findings,
        note,
    }
}

// ----------------------------------------------------------------- output

/// `<level>: <file>:<line>: [<rule>] <message>`
fn finding_line(f: &Finding) -> String {
    format!(
        "{}: {}:{}: [{}] {}\n",
        f.level.word(),
        f.file,
        f.line,
        f.rule,
        f.message
    )
}

pub fn render_text(a: &Analysis) -> String {
    let mut s = String::new();
    for f in &a.findings {
        s.push_str(&finding_line(f));
    }
    if let Some(note) = &a.note {
        s.push_str(&format!("note: {note}\n"));
    }
    s.push_str(&a.summary_line());
    s.push('\n');
    s
}

#[derive(Serialize)]
struct Summary {
    nodes: usize,
    edges: usize,
    errors: usize,
    warnings: usize,
}

#[derive(Serialize)]
struct CheckJson<'a> {
    status: Status,
    summary: Summary,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: &'a Option<String>,
    findings: &'a [Finding],
}

pub fn render_check_json(a: &Analysis) -> Result<String, String> {
    let v = CheckJson {
        status: a.graph.status,
        summary: Summary {
            nodes: a.graph.nodes.len(),
            edges: a.graph.edges.len(),
            errors: a.errors(),
            warnings: a.warnings(),
        },
        note: &a.note,
        findings: &a.findings,
    };
    pretty(&v)
}

pub fn render_graph(a: &Analysis) -> Result<String, String> {
    pretty(&a.graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn_detection_is_word_exact() {
        let src = "pub fn test_a() {}\nasync fn  test_b<T>() {}\nfn test_ab() {}\nlet fn_test_c = 1;\n// fn test_d\n";
        assert!(defines_fn(src, "test_a"));
        assert!(defines_fn(src, "test_b"));
        assert!(defines_fn(src, "test_ab"));
        assert!(
            !defines_fn(src, "test_c"),
            "`fn_test_c` is not a fn definition"
        );
        assert!(!defines_fn(src, "test"), "prefix of test_a is not a match");
        assert!(!defines_fn(src, "test_zzz"));
    }

    #[test]
    fn paths_escaping_the_repo_are_rejected() {
        let repo = Repo::new(Path::new("/nonexistent-root"));
        assert!(repo.test_exists("../x.rs::test_a").is_err());
        assert!(repo.test_exists("/etc/passwd::test_a").is_err());
        assert!(repo.test_exists("no-separator").is_err());
        assert!(repo.path_exists("..").is_err());
    }
}
