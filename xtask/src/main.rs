//! `cargo xtask`: repository tooling for Relativist.
//!
//! ```text
//! cargo xtask kb build [--root docs/kb] [--repo-root <git toplevel>] [--out target/kb/kb.json]
//! cargo xtask kb check [--root docs/kb] [--repo-root <git toplevel>] [--format text|json] [--strict]
//! cargo xtask kb catalog [--root docs] [--repo-root <git toplevel>] [--file docs/README.md]
//!                        [--format text|json] [--check]
//! ```
//!
//! Exit codes: 0 report mode (findings never fail), 1 a gate failed (`--strict`
//! with an error finding, `catalog --check` not `ok`, broken catalog markers,
//! no doc that `catalog` can list),
//! 2 tool failure (bad usage, unreadable root, write error).

mod kb;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage:
  cargo xtask kb build [--root <dir>] [--repo-root <dir>] [--out <file>]
  cargo xtask kb check [--root <dir>] [--repo-root <dir>] [--format text|json] [--strict]
  cargo xtask kb catalog [--root <dir>] [--repo-root <dir>] [--file <file>] [--format text|json]
                         [--check]

defaults: --repo-root = the enclosing git work tree, --root = <repo-root>/docs/kb (catalog:
          <repo-root>/docs), --out = <repo-root>/target/kb/kb.json,
          --file = <repo-root>/docs/README.md, --format text";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
}

struct Args {
    root: Option<PathBuf>,
    repo_root: Option<PathBuf>,
    out: Option<PathBuf>,
    format: Format,
    strict: bool,
    file: Option<PathBuf>,
    check: bool,
}

fn parse_flags(verb: &str, args: &[String]) -> Result<Args, String> {
    let mut a = Args {
        root: None,
        repo_root: None,
        out: None,
        format: Format::Text,
        strict: false,
        file: None,
        check: false,
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = |flag: &str| -> Result<String, String> {
            inline
                .clone()
                .or_else(|| it.next().cloned())
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match (verb, name) {
            (_, "--root") => a.root = Some(PathBuf::from(value("--root")?)),
            (_, "--repo-root") => a.repo_root = Some(PathBuf::from(value("--repo-root")?)),
            ("build", "--out") => a.out = Some(PathBuf::from(value("--out")?)),
            ("check" | "catalog", "--format") => {
                a.format = match value("--format")?.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    other => {
                        return Err(format!("--format must be `text` or `json`, not `{other}`"))
                    }
                }
            }
            ("check", "--strict") if inline.is_none() => a.strict = true,
            ("catalog", "--file") => a.file = Some(PathBuf::from(value("--file")?)),
            ("catalog", "--check") if inline.is_none() => a.check = true,
            _ => return Err(format!("unknown argument `{arg}` for `kb {verb}`")),
        }
    }
    Ok(a)
}

/// The directory that contains `.git` (a directory, or a file in a worktree).
fn find_repo_root() -> Result<PathBuf, String> {
    let cwd = env::current_dir().map_err(|e| format!("cannot read the working directory: {e}"))?;
    cwd.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
        .ok_or_else(|| "not inside a git work tree; pass --repo-root".to_string())
}

fn absolute(p: &Path) -> Result<PathBuf, String> {
    if p.is_absolute() {
        return Ok(p.to_path_buf());
    }
    env::current_dir()
        .map(|c| c.join(p))
        .map_err(|e| format!("cannot read the working directory: {e}"))
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(path, content).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn run_catalog(args: &Args, repo_root: &Path) -> Result<u8, String> {
    let docs = repo_root.join("docs");
    let root = match &args.root {
        Some(p) => absolute(p)?,
        None => docs.clone(),
    };
    let file = match &args.file {
        Some(p) => absolute(p)?,
        None => docs.join("README.md"),
    };
    let report = kb::catalog::run(&root, &file, repo_root, args.check)?;
    if let Some(content) = &report.write {
        write_file(&file, content)?;
    }
    match args.format {
        Format::Text => print!("{}", kb::catalog::render_text(&report)),
        Format::Json => print!("{}", kb::catalog::render_json(&report)?),
    }
    Ok(report.exit_code(args.check))
}

fn run(argv: &[String]) -> Result<u8, String> {
    let [group, verb, rest @ ..] = argv else {
        return Err(format!("missing command\n{USAGE}"));
    };
    if group != "kb" || !matches!(verb.as_str(), "build" | "check" | "catalog") {
        return Err(format!("unknown command `{}`\n{USAGE}", argv.join(" ")));
    }
    let args = parse_flags(verb, rest).map_err(|e| format!("{e}\n{USAGE}"))?;
    let repo_root = match &args.repo_root {
        Some(p) => absolute(p)?,
        None => find_repo_root()?,
    };
    if verb == "catalog" {
        return run_catalog(&args, &repo_root);
    }
    let root = match &args.root {
        Some(p) => absolute(p)?,
        None => repo_root.join("docs").join("kb"),
    };
    let out = match &args.out {
        Some(p) => absolute(p)?,
        None => repo_root.join("target").join("kb").join("kb.json"),
    };
    let analysis = match kb::analyze(&root, &repo_root) {
        Ok(a) => a,
        Err(e) => {
            if verb == "build" {
                // Best effort: an older kb.json must not keep saying `ok`.
                if let Ok(json) = kb::render_error_graph(&e) {
                    let _ = write_file(&out, &json);
                }
            }
            return Err(e);
        }
    };

    if verb == "build" {
        write_file(&out, &kb::render_graph(&analysis)?)?;
        println!("{}", analysis.summary_line());
        return Ok(0);
    }

    match args.format {
        Format::Text => print!("{}", kb::render_text(&analysis)),
        Format::Json => print!("{}", kb::render_check_json(&analysis)?),
    }
    Ok(u8::from(args.strict && analysis.errors() > 0))
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    match run(&argv) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("kb: error: {msg}");
            ExitCode::from(2)
        }
    }
}
