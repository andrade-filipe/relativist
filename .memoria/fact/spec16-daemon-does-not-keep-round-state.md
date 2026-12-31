---
type: fact
description: "SPEC-16 worker daemon mode (v0.11.0) keeps workers alive between jobs, not their state between BSP rounds, so it does not close the break-even gap."
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

SPEC-16 keeps workers alive between coordinator invocations, for convenience during benchmark campaigns. Within a job, each round still receives a full `AssignPartition`. It solves campaign automation; the per-round overhead gap needs roadmap item 2.26.
