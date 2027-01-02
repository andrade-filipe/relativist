---
id: concept/grid-cycle
type: concept
title: The grid cycle, its roles and execution modes
aliases: [SPEC-00/grid-roles, SPEC-00/execution-modes, SPEC-00/layers, SPEC-13/R1, SPEC-13/R2, SPEC-13/R40]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/protocol/, relativist-core/src/coordinator.rs, relativist-core/src/worker.rs]
verified_by: []
depends_on: [concept/partition-model, contract/grid-loop]
status: current
---

Relativist is Bulk Synchronous Parallel: a **round** is one superstep of split, distribute, local reduction to local normal form,
collect, merge, border resolution. The barrier at collect is what lets the coordinator see a consistent net.

- **Coordinator:** splits, dispatches, merges, reduces the border redexes, decides whether another round is needed. Apart from the
  hybrid option, it does not reduce partitions.
- **Worker:** reduces its partition alone, never talks to other workers, creates ids only in its own range
  ([[decision/static-id-ranges]]). `WorkerId` runs from 0 to n-1.

Execution modes: **direct** (`relativist reduce`, plain `reduce_all`, the sequential baseline for G1 and speedup), **local**
(`relativist local`, the grid loop in one process, partitions reduced one after another, no transport) and **distributed**
(`relativist coordinator` and `worker` over TCP). Local and distributed are two implementations of one behaviour: fix and test both.

**Layering.** `net`, `reduction`, `partition` and `merge` are pure and synchronous: no async, no I/O. `protocol`, `coordinator` and
`worker` use tokio and depend on the core, never the reverse. This is why the core can be tested without a network.
