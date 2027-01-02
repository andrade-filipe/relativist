---
id: concept/delta-protocol
type: concept
title: The delta protocol - stateful workers and border changes only
aliases: [SPEC-19/R8, SPEC-19/R9, SPEC-19/R10, SPEC-19/R18, SPEC-19/R19, SPEC-19/R20, SPEC-19/R21, SPEC-19/R22, SPEC-19/R42, SPEC-19/R45, SPEC-19/R46, SPEC-19/R47]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/merge/border_graph.rs, relativist-core/src/worker.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::ut_0396_03_run_grid_entry_with_delta_mode_true_and_no_dispatch_panics
  - relativist-core/src/merge/grid.rs::r42_default_delta_mode_preserves_v1_smoke_output
depends_on: [concept/grid-cycle, concept/freeport-and-border]
status: current
---

**What runs today:** no command runs it. The loop (`run_grid_delta`), the border graph, the resolver, the worker handlers and
the messages exist and are tested in process. `local --delta-mode` is refused; `coordinator --delta-mode` is accepted and
still runs the full-partition cycle. It is off by default.

**Why.** The full-partition cycle resends every partition each round: wire cost grows with the net, not with the work done.
Under strict BSP, cascade workloads resend almost identical bytes. Cheaper transport and codecs only shrink the constant. Workers that keep state and
exchange only changes are the pattern of Pregel and Giraph.

**Shape.** Round 0 sends each worker its partition, once. After that a worker keeps it, and only **border changes** travel. The
coordinator keeps a `BorderGraph` (the two ends of every cross-partition wire, and which ends are principal pairs) instead
of the merged net, plus a cached copy of each partition (`docs/adr/0004-coordinator-caches-partitions.md`). At the end it
collects the final partitions and merges once. The border graph is pure core: no I/O, and
the set of active pairs is updated incrementally.

It pays when partitions are large, the active border small, rounds many and the network is the bottleneck. BSP was kept over
streaming reduction because its correctness argument is understood. It assumes a fixed set of workers. Of the delta metrics designed (bytes, border resolutions and coordinator
time per round, to find the break-even point) only `delta_mode` and `delta_max_rounds_hit` exist.

See [[contract/delta-round]], [[decision/coordinator-resolves-borders]], [[invariant/delta-border-equivalence]].
