---
type: rule
description: "PRs need green CI (fmt, clippy with `-D warnings`, library tests, release build, cargo-deny, semgrep, `xtask kb`); a pre-push hook with fmt, clippy and `cargo test --lib` is recommended (`git config core.hooksPath .githooks`, once per clone)."
sources: [{ resource: "90037db:CONTRIBUTING.md#L115-L175" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and the pre-push hook are gone: `./check.sh` is the one gate, run by `line / check` beside `line / guard` and `line / review`, and the only local hook is `.githooks/pre-commit`, which runs `./check.sh fmt` (`CONTRIBUTING.md`).

- Prerequisites: stable Rust via rustup; Docker optional, for distributed tests.
- Commands: `cargo build`, `cargo test`, `cargo clippy --all-features -- -D warnings`, `cargo fmt --check`.
- All PRs need green CI. `CONTRIBUTING.md` words it as "the three gates above on every feature profile", but `.github/workflows/ci.yml` requires something different:
  - fmt, clippy, doctests and semgrep (the project rules in `.semgrep` block) run once, in the default column.
  - Tests are the library tests (`--lib`), not the full `cargo test`. They run on the default profile, with `streaming-no-recycle`, and with `tls` (only the `security::` tests).
  - It also requires `cargo build --release`, cargo-deny (licenses, bans, sources), and the `xtask` tests plus `cargo xtask kb check --strict`.
  - The aggregator check is named `Check, Lint, Test, Build` and fails unless every job succeeded.
- Recommended, not required: `git config core.hooksPath .githooks` once per clone. The `pre-push` hook runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` and `cargo test --lib`, so a failure is caught before the PR turns red. It covers only the essential part of CI: the release build, cargo-deny, semgrep and the kb checks run only there. The hook section of `CONTRIBUTING.md` still describes it as lint only and writes its clippy as `cargo clippy -- -D warnings`, without `--all-features`; the hook file is what runs.
- Emergency bypass: `git push --no-verify`; CI still enforces the gate.

Check: CI on the PR and `.githooks/pre-push` (both exist).
