---
id: contract/grid-metrics
type: contract
title: GridMetrics and WorkerRoundStats
aliases: [SPEC-05/R13, SPEC-05/R19, SPEC-05/R34, SPEC-05/R35, SPEC-05/R35a, SPEC-05/R36, SPEC-05/R37, SPEC-06/R33, SPEC-06/R35]
modules: [relativist-core/src/merge/types.rs, relativist-core/src/merge/grid.rs, relativist-core/src/protocol/coordinator.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_run_grid_metrics_single_round
  - relativist-core/src/merge/grid.rs::test_run_grid_total_time_populated
  - relativist-core/src/merge/types.rs::test_worker_round_stats_serde
  - relativist-core/src/merge/types.rs::test_worker_round_stats_by_rule_size
  - relativist-core/src/merge/types.rs::test_total_network_bytes
  - relativist-core/src/protocol/coordinator.rs::test_metrics_port_series_agree_with_grid_metrics
depends_on: [contract/reduction-loop, contract/rule-dispatch]
status: current
---

Benchmarks and the metrics endpoint depend on these meanings.

- `total_interactions` = local plus border interactions over all rounds; `total_interactions_by_rule` in the order of
  [[contract/rule-dispatch]]. Worker work and border work are kept **apart** per round.
- `border_redexes_per_round` counts what the merge found; `agents_per_round` is taken at the start of a round.
- `merge_time_per_round` is structural merge only; `border_reduce_time_per_round` is the resolution after it.
  `compute_time_per_round` differs by path: in process it is the wall clock of the sequential worker loop, index rebuild included;
  over TCP it is the slowest worker's `reduce_all` time. `index_rebuild_time_per_round` is declared and no path fills it today.
- Bytes and network times are filled by the distributed coordinator only.
- `converged` is false when a round limit stopped the run.
- `WorkerRoundStats` travels on the wire inside the partition result, so adding or changing a field is a protocol change. Its
  `local_redexes` is the number of interactions the worker performed.
