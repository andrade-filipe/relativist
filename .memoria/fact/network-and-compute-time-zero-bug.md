---
type: fact
description: "network_time_secs and compute_time_secs read 0.0 in v2 because the distributed path never filled the Vecs; D-012 fixed it, aggregating compute with MAX."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L163-L178" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:44Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Network.** `network_send_time_per_round` and `network_recv_time_per_round` (`Vec<Duration>`, `relativist-core/src/merge/types.rs:69,72`) were read by `relativist-core/src/bench/suite.rs:621-625` but no production path pushed to them, so an empty zip gave 0.0. v1 had the metric (~0.29 s/round on ep 500k w=1); the SPEC-17 refactor moved I/O into the trait without the timing hooks. Fix: commit `fd2cafe` (TASK-0615) times `recv_frame`/`send_frame` in `protocol/coordinator.rs`.

**Compute.** Same family: `GridMetrics::compute_time_per_round` was filled in-process (`merge/grid.rs`) but not across TCP. Only `partition_time_secs` (~7 µs/round) and `merge_time_secs` (~50 ms/round) were non-zero. Fix: commit `ca3634c` (TASK-0616), from `WorkerRoundStats.reduce_duration_secs`.

**Pitfall.** Aggregate worker compute time with **MAX, not SUM** (QA-D012-001): SUM over parallel workers gives `compute_time > wall_clock` and a negative `overhead_ratio`. MAX is the BSP critical path and keeps `compute_time ≤ wall_clock`, enforced by IT-0616-A6 (commit `c439182`).
