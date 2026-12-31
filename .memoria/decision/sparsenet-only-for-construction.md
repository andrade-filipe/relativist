---
type: decision
description: "SparseNet is used only for construction and partitioning, never the reduction hot path (R23, CI-linted), because dense arenas win on cache."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L87-L104" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:25Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`SparseNet` is `HashMap`-backed with no tombstones. It is for construction and partitioning only, never the reduction hot path (R23, CI-linted), since dense arenas win on cache. Together with the free-list, it is one of two independent mechanisms that keep per-partition memory near the live-agent count.

The choice is automatic, evaluated once per `build_subnet`: sparse when `effective_arena_size = max_live_id + 1 > 4 × live_agent_count`. This is the D-011 fix: it replaced an over-eager `id_range` metric and removed a +83% regression.
