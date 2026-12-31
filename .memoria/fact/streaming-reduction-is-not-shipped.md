---
type: fact
description: "Asynchronous streaming reduction is pending; what shipped is strict BSP (multi-round) and streaming net generation, both different things."
sources: [{ resource: "90037db:docs/roadmap.md#L92-L125" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Proposal: replace barrier BSP with asynchronous streaming; workers use `reduce_n(budget)` to return partial results and the coordinator merges incrementally. High complexity: new `PartialPartitionResult` message and ARG-001 P3 reformulated under weaker synchronization.
- Strict BSP (SPEC-05 R30a, `--strict-bsp`, v0.10.0-bench) is still batch BSP. It resolved the multi-round limitation (L2): `rounds > 1` is observable on cross-partition topologies (`cascade_cross(N) = N` rounds, `dual_tree(d) = d` rounds with workers ≥ 2).
- D-010 SPEC-21 shipped streaming net **generation**.
- 2.17 Streaming arithmetic encoding (pending, Low-Medium): e.g. `add(S(x), y) = S(add(x, y))` releases incrementally; only pays off in distributed mode once 2.16 exists.
