---
id: contract/grid-loop
type: contract
title: run_grid - the round loop
aliases: [SPEC-05/R24, SPEC-05/R25, SPEC-05/R26, SPEC-05/R27, SPEC-05/R28, SPEC-05/R29, SPEC-05/R41, SPEC-13/R3]
modules: [relativist-core/src/merge/grid.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_run_grid_already_normal_form
  - relativist-core/src/merge/grid.rs::test_run_grid_max_rounds_zero
  - relativist-core/src/merge/grid.rs::test_run_grid_single_worker
  - relativist-core/src/merge/grid.rs::test_run_grid_internal_redexes
  - relativist-core/src/merge/grid.rs::test_strict_bsp_already_normal_form
depends_on: [contract/partition-split, contract/merge, decision/lenient-and-strict-bsp, invariant/grid-termination]
status: current
---

`run_grid(net, &GridConfig, strategy) -> (net, GridMetrics)` is the in-process cycle.

- A net already in normal form returns at once: `converged`, 0 rounds.
- `num_workers == 1` is one `reduce_all` with no split or merge (1 round). `0` panics.
- Each round: split, reduce every partition, rebuild indices, merge, resolve borders. The loop ends when, after dropping stale
  entries, the merged queue is empty; otherwise it repartitions.
- `max_rounds = Some(k)` is a safeguard for non-terminating nets and rule bugs: the partial net comes back with `converged = false`.
  The default is no limit. With one worker only `k == 0` has an effect.
- Debug builds, on the multi-worker path, also scan the whole net at the end for an active pair missing from the queue: if `connect` ever failed to queue
  one, an empty queue would pass for normal form. Release builds trust the queue.

```text
let (out, m) = run_grid(net, &GridConfig { num_workers: 4, ..Default::default() }, &ContiguousIdStrategy);
```
