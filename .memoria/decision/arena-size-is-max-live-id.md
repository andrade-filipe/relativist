---
type: decision
description: "Dense/sparse routing uses effective_arena_size = max_live_id + 1, not the planning ID range, which SPEC-22 blames for a +83% wall-clock regression; the measured recovery came from the whole D-011 fix bundle."
sources: [{ resource: "90037db:README.md#L83-L94" }, { resource: "90037db:docs/benchmarks/d011-perf-fix-verification-2026-05-04.md#L83-L136" }, { resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:59Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- D-011 amended SPEC-22 R22+R30: `effective_arena_size = max_live_id + 1` replaces the misleading planning-range metric.
- Sparse representation (`HashMap<AgentId, Agent>` + `HashMap<(AgentId, PortId), PortRef>`) is for partitions where dense allocation would overflow; routed by `effective_arena_size > 4 × live_agent_count` (SPEC-22 v2.4).
- The partition-perf BLOCKER of 2026-05-04 was a +83% wall-clock regression on `ep_annihilation_con 5M w=2`. The SPEC-22 D-011 amendment attributes it to the old metric, which routed every healthy partition through the sparse branch.
- The measured recovery (from ~1.83× to ~1.11× the v1 median) is not credited to the metric alone. `docs/benchmarks/d011-perf-fix-verification-2026-05-04.md` measured the bundle together: the metric correction, the Bug 1 fix (`freeport_redirects` propagation), the Bug 2 fix (`next_id = id_range.start`) and the AF-2/AF-3 forwarding-table corrections.
