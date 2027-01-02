---
id: decision/coordinator-resolves-borders
type: decision
title: The delta coordinator resolves border pairs, workers allocate the ids
aliases: [SPEC-19/R13, SPEC-19/R14, SPEC-19/R48]
modules: [relativist-core/src/merge/border_resolver.rs, relativist-core/src/merge/grid.rs]
verified_by:
  - relativist-core/src/merge/grid_delta_integration_tests.rs::ut_d005_06_new_borders_plumbed_into_round_n_plus_3_round_start
depends_on: [contract/interaction-rules, decision/static-id-ranges]
status: current
---

Applies to the delta loop only ([[concept/delta-protocol]]).

**Context.** A border pair needs both agents in one place, and rules such as CON-DUP create agents that need ids in some worker's range.

**Options.** Resolution: at the coordinator, or worker to worker (needs new connections, discovery and security, and breaks
the star). Ids: (a) the coordinator takes them from a reserved high range; (b) it asks the worker, which echoes the id back.

**Outcome.** The coordinator resolves, with the same six rules as local reduction, on a cached copy of the partitions rather
than asking for the two agents: `docs/adr/0004-coordinator-caches-partitions.md`. What changed at each border goes back to the
workers concerned as deltas, in the next `RoundStart`.

Ids: (b). An arena is a `Vec` indexed by id, so ids near `u32::MAX` would force a gigantic arena and break the dense
per-worker ranges. The price is **one extra round** for every border rule that creates agents (CON-DUP, CON-ERA, DUP-ERA):
detected in round N, minted in N+1, its new borders usable in N+2. The top 10 000 ids stay reserved (they serve as slot markers), so (a) can be reopened if arenas
become sparse. An echo for a request that does not exist is a protocol violation.
