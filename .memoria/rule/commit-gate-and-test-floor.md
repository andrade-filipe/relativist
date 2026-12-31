---
type: rule
description: "Partly out of date, open the note: Before committing, fmt, clippy -D warnings and tests pass with no regression; CI requires the --lib tests, not the full cargo test; the v1 floor of 690 tests never drops."
sources: [{ resource: "90037db:CLAUDE.md#L113-L121" }, { resource: "90037db:CODING_STANDARDS.md#L1-L56" }, { resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L1-L46" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The gate is ./check.sh, run before opening a pull request and by CI as line / check; ci.yml is gone, and the whole cargo test must not be run on a developer machine (check.sh, AGENTS.md, CODING_STANDARDS.md).

`CODING_STANDARDS.md` asks that all of these pass before any commit, with zero regressions in test count:

```bash
cargo test
cargo clippy --all-features -- -D warnings
cargo fmt --check
```

- That file says CI enforces the three, which is out of date for the full `cargo test`. The required gate (`.github/workflows/ci.yml`) runs fmt, clippy and the library tests (`--workspace --lib`), plus the `streaming-no-recycle` and `tls` feature columns, doctests and the xtask tests. The full suite runs in `extended-tests.yml` (weekly or manual) and does not block a merge.
- The frozen v1 floor (690 tests, on `v1-feature-complete`) never drops. New code means new tests; the count never silently goes down.
- The sources differ on the exact commands. The v2 rules define the gate as fmt + clippy + `cargo test --lib`; the W0 plan uses `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --lib`.
- `docs/TESTING.md` describes the test tiers: the essential `--lib` gate and optional integration, plus environment-fragile `#[ignore]` tests that are run by hand.
