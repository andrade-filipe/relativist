---
id: decision/bsp-star-topology
type: decision
title: "Bulk Synchronous Parallel on a star, not MapReduce or dataflow"
aliases: [SPEC-13/R4a, SPEC-13/R27, SPEC-13/R35]
modules: [relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs]
verified_by: []
depends_on: [concept/grid-cycle, decision/centralized-merge]
status: current
---

**Context.** Border redexes make reduction iterative, and the merge needs every partition at once.

**Options.** (a) Bulk Synchronous Parallel (BSP). (b) MapReduce: single pass, and its reduce is a key-value aggregation that cannot
reconnect a graph, so it would need an outer loop that is BSP again. (c) Dataflow: built for a graph of different operations, while
this is one operation repeated; it also allows partial progress, which breaks the merge.

**Outcome.** (a): superstep = round, barrier = the coordinator waits for all results of that round. Workers connect only to the
coordinator (star): worker-to-worker links would serve only direct border resolution, rejected in [[decision/centralized-merge]].
Workers share no mutable state; the coordinator is the single point of aggregation.
