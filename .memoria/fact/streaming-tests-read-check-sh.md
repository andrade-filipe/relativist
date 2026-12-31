---
type: fact
description: "Two tests, IT-0591-04 and IT-0591-05, read the `cargo nextest run` lines of `check.sh`: if the line with `--features streaming-no-recycle` or the one with `--workspace` leaves that file, they fail, but only in the weekly run."
sources: [{ resource: "relativist-core/tests/spec22_streaming_no_recycle.rs" }, { resource: "check.sh" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:44:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

They want a line with `--features streaming-no-recycle`, and a line with `--workspace` without that feature. The file is in `tests/`, which `./check.sh` does not run on a pull request. After a change to those lines, run `cargo test --test spec22_streaming_no_recycle`.

They used to read the `test-args:` of `.github/workflows/ci.yml`, which is gone.
