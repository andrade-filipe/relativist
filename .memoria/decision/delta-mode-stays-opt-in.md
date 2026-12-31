---
type: decision
description: "Delta mode is opt-in by design, but no command runs it yet: `local` rejects the flag, the TCP coordinator ignores it, and amendment D3d still lacks a formal proof."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L12-L37" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:17Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Delta mode stays opt-in (SPEC-19).

- v1 re-sends whole partitions every round (O(N)); in the delta design, workers keep their partition and exchange only border deltas (O(|deltas|), typically << N). The coordinator tracks a `BorderGraph` and rebuilds the full net once, at convergence.
- Global Normal Form (DC-C5) needs, in the same round: all workers with zero local redexes, zero active pairs in the `BorderGraph`, and no new delta.
- The design is meant for when partitions are large (MB–GB), the active border small (hundreds of ports), rounds many (`cascade_cross`, `dual_tree`) and the network is the bottleneck. Skip when a partition fits in a few KB and rounds are CPU-bound.
- `--delta-mode` (default `false`) is rejected on `local`, which lacks a coordinator runtime (SPEC-19 R20); the error message says the TCP-backed `WorkerDispatch` has not shipped.
- In place now: the delta loop `run_grid_delta` (`merge/grid.rs`) and the delta wire messages exist, but only tests run the loop. `coordinator` accepts `--delta-mode` and still runs the v1 full-partition cycle: `protocol/coordinator.rs` and `protocol/worker.rs` handle neither the flag nor `InitialPartition`/`RoundStart`.
- Planned, not in place: workers learn the mode from the handshake, with no worker flag. Worker and coordinator must share the same version.
- Default stays v1 full-partition (zero regression). D3d (incremental border-redex detection equals full `merge()+findBorderRedexes()`) rests on an informal argument plus extensive tests; formal proof pending (SPEC-19 §8).
