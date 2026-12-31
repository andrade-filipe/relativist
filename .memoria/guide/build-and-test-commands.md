---
type: guide
description: "Before every push pass fmt --check, clippy -D warnings and cargo test --lib; git config core.hooksPath .githooks runs them for you."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `./check.sh` is now the one command to pass before opening a pull request, the `.githooks` hook is a pre-commit that runs only `./check.sh fmt`, and plain `cargo test` must not be run on a developer machine (AGENTS.md, check.sh, .githooks/pre-commit).

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib                      # fast gate: engine, partition, merge, G1
cargo test --doc --workspace
cargo test                            # optional and slow: adds integration tests
semgrep scan --config .semgrep --error --metrics=off .   # project rules, if semgrep is installed
```

- The first three must pass before every push; `git config core.hooksPath .githooks` runs them.
- The toolchain comes from `rust-toolchain.toml`.
- Test tiers: `docs/TESTING.md`.

As written in the AGENTS.md draft (not yet active).
