---
type: fact
description: "Partly out of date, open the note: Extended Tests failed 16/16 on a test asserting the literal `cargo test\\n` in `ci.yml`, then GitHub disabled the schedule for inactivity; fixed in #46."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L273-L330" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` and its `test-args` are gone: `it_0591_05_…` now reads the `cargo nextest run` lines of `check.sh` (relativist-core/tests/spec22_streaming_no_recycle.rs), and `extended-tests.yml` runs `./check.sh suite suite-streaming`.

Why Extended Tests died (found 2026-12-17):

- `it_0591_05_…` at `relativist-core/tests/spec22_streaming_no_recycle.rs:287` (line number of that date) required `cargo test\n`, but `ci.yml` at that time ran `cargo test --lib`. The schedule was then disabled (`disabled_inactivity`).
- Other failures can hide behind the first, since `cargo test` stops at the first failing test binary; use `--no-fail-fast`.
- Planned fix (W0 Task 4, branch `feature/w0-extended-tests`): at least one `ci.yml` line whose trimmed text starts with `run: cargo test` lacks `streaming-no-recycle`, and at least one has it; keep the test name and intent comment. The W1 plan (`docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md:33`) lists the W0 PRs, Extended Tests among them, to be merged first.

In place now (develop on 2026-12-26):

- `CHANGELOG.md` records the workflow as green again (#46). `extended-tests.yml` runs weekly and by hand, with `--no-fail-fast`.
- `ci.yml` is a thin caller of the shared `rust-ci.yml` (#53), which runs the library tests under nextest. It has no `run: cargo test` line for them, only `test-args` inputs.
- `it_0591_05_…` reads those `test-args`: the default column (the one with `--workspace`) must not carry `streaming-no-recycle`, and at least one column must.
