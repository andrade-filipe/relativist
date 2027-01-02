---
id: decision/centralized-merge
type: decision
title: The coordinator merges the whole net
aliases: []
modules: [relativist-core/src/merge/core.rs, relativist-core/src/protocol/coordinator.rs]
verified_by: []
depends_on: [contract/merge]
status: current
---

**Context.** Redexes cut by the partitioning need both agents in one place.

**Options.** (a) Central merge at the coordinator. (b) Agent migration between workers: much more code, cascades of migrations under
CON-DUP, global ownership state. (c) Peer-to-peer resolution: O(n^2) channels, distributed termination detection, deadlock risk.
(d) Half-merge of partial results: hard to integrate the agents CON-DUP creates. (e) Partitioning that never cuts a future
interaction: impossible in general (Mackie).

**Outcome.** (a). One party sees the global net, so correctness is evident and testable; the goal was to validate G1, not to minimise
communication, and the Haskell prototype had already run this design without a failure. The cost is that the coordinator holds the whole net each round. The delta protocol is the later, separate answer to
that cost.
