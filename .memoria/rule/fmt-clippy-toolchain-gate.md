---
type: rule
description: "Partly out of date, open the note: fmt and clippy `-D warnings` are required on toolchain 1.96.0, but clippy lacks `--workspace` (so `xtask` looks unlinted) and the pre-push hook is opt-in."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L36-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** fmt and clippy (still without `--workspace`) run as steps of `./check.sh` under `line / check`, not through `rust-ci.yml` or an aggregator, and the pre-push hook is replaced by an opt-in `pre-commit` hook that runs only `./check.sh fmt` (`check.sh`, `.githooks/pre-commit`).

[ran] means the command was run for the source page; [not run] proofs were skipped because cargo and semgrep were out of bounds while a benchmark was running.

- **fmt**, `cargo fmt --check` (CLAUDE.md L23, L116): `rust-ci.yml:92`, aggregator, `.githooks/pre-push:15`. Proof (double space → `gate / fmt + clippy` red) [not run].
- **clippy**, `cargo clippy … -D warnings` (L24, L116): `rust-ci.yml:93`, aggregator, `.githooks/pre-push:18`. Without `--workspace`, cargo uses `default-members` (`Cargo.toml:5`), which excludes `xtask`. To add in the shared workflow; it affects its other callers. Proof (unused variable in `xtask/src/main.rs`: green before, red after) [not run].
- **Toolchain 1.96.0** (L32): `rust-toolchain.toml:8`; CI installs from it (`rust-ci.yml:89-90`). `grep channel rust-toolchain.toml` → `channel = "1.96.0"` [ran]. Stop repeating the number in prose.
- **Pre-push gate** (L22, L33): nothing checks it is on; it was off in the clone used. Keep it opt-in since CI repeats the gate; a harness may set it at session start. `git config core.hooksPath` gives `.githooks` when on [ran; empty there]. It takes minutes per push and skips semgrep, doctests and cargo-deny.

Check: fmt and clippy CI jobs exist; `--workspace` in the shared `rust-ci.yml` is still to be added.
