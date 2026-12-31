---
type: fact
description: "`ci.yml` is already a thin caller, and IT-0591-04/05 now read its `test-args:` inputs; before that fix they read its `run: cargo test` lines and would have failed silently in the optional Extended Tests tier."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
status: deprecated
superseded_by: "../fact/streaming-tests-read-check-sh.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `ci.yml` is gone, and IT-0591-04/05 now read the `cargo nextest run` lines of `check.sh` (`relativist-core/tests/spec22_streaming_no_recycle.rs`).

Coupling between `ci.yml` text and tests (C3).

C3, as planned on 2026-12-18: Relativist's `ci.yml` becomes a caller of `.github`'s `rust-ci.yml` at a SHA (lint, test, deny, coverage). In place now: `ci.yml` is that thin caller, pinned by SHA. cargo-deny stayed as a job in `ci.yml`, because its check name is a required one, and coverage has its own workflow, `coverage.yml`.

`relativist-core/tests/spec22_streaming_no_recycle.rs` (IT-0591-04/05) used to read the text of `ci.yml` and assert its `run: cargo test` lines. The plan warned that once those lines were gone the tests would fail, silently because they run in the optional Extended Tests tier. It asked for a fix in the same PR: replace them with a check on the reusable workflow's inputs (the feature column), or delete them with a reason.

The first option is what is in place: the tests still read the text of `ci.yml`, but now its `test-args:` inputs. IT-0591-04 asserts that one call carries `--features streaming-no-recycle`; IT-0591-05 asserts that the default column (`--workspace`) does not carry the feature and that at least one call does.
