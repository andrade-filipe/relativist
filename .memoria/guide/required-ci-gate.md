---
type: guide
description: "The required check `Check, Lint, Test, Build` runs fmt, clippy, lib tests, feature tests, doc and xtask tests, kb check, cargo deny, release build and semgrep (~2-3 min); the pre-push hook runs only fmt, clippy and lib tests."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L57-L85" }, { resource: "90037db:CONTRIBUTING.md#L53-L114" }, { resource: "90037db:docs/TESTING.md#L12-L93" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and the pre-push hook are gone: the required check `line / check` runs `./check.sh` (about 5 minutes uncached), alongside `line / guard` and `line / review`, and the only hook is a pre-commit that runs `./check.sh fmt` (check.sh, .github/workflows/pr.yml, docs/TESTING.md, CONTRIBUTING.md).

`ci.yml` is a thin caller of the shared `rust-ci.yml` (`andrade-filipe/.github`, pinned by SHA). It blocks merges and runs on every push to `main` or `develop` and on every PR into them.

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo nextest run --workspace --lib           # core engine + G1 (CI uploads the JUnit report)
cargo nextest run --lib --features streaming-no-recycle
cargo nextest run -p relativist-core --lib --features tls security::
cargo test --doc --workspace
cargo test -p xtask                           # repository tooling
cargo xtask kb check --strict                 # docs/kb: links, frontmatter, tests that nodes name
cargo deny --all-features check licenses bans sources
cargo build --release
semgrep scan --config .semgrep --error .      # pure core, dependency direction, unsafe, anyhow, prints, SPEC-22
```

- Without nextest, `cargo test --lib` is equivalent to the `--workspace --lib` line.
- The required check is an aggregator job that fails unless every job of the caller succeeded.
- `cargo test --lib` (~1700 tests: the six reduction rules, partition/merge, SPEC-01 invariants, G1) deliberately skips the `tests/` binaries.
- The pre-push hook (`.githooks/pre-push`) runs only part of the gate: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --lib`. The other commands above run in CI, or by hand.
- `CONTRIBUTING.md` (2026-06-26) names only three checks: fmt, clippy and `cargo test --lib`. `CODING_STANDARDS.md` (2026-06-26) also names three, but its test command is the full `cargo test`, which CI does not require. `docs/TESTING.md` (2026-12-25) has the fuller list above.
