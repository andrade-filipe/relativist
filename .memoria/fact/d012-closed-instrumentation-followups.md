---
type: fact
description: "D-012 (2026-05-05) restored network and compute timing and distributed MIPS, and made `cargo test --release` compile (TASK-0615 to 0618)."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L262-L290" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| ID | Severity | Fix | Closure |
|---|---|---|---|
| D-011-FU-NETMETRIC | HIGH | Restored `network_send/recv_time_per_round` push sites | TASK-0615, `fd2cafe`; closes RF-04 |
| D-011-FU-COMPMETRIC | HIGH | Per-worker `compute_time` aggregated into coordinator metrics | TASK-0616, `ca3634c` (SUM), fixed to MAX in `c439182` (Stage 6, QA-D012-001); closes RF-05 |
| D-011-FU-MIPS | LOW | `total_interactions` accounting end to end (path a; the other option was removing the columns) | TASK-0618, `ac828f9` + `c439182` (bash hardcode patched, IT-0618-A4 added); closes RF-07 for the distributed path |
| D-011-FU-RELEASE-TESTS | MEDIUM | `cargo test --release` compiles | TASK-0617, `360d6ea`; unrelated to the RFs, unblocked the release CI lane |
