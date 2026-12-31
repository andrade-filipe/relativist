---
type: idea
description: "An mmap-backed Net could hold giant nets on one node; pending and low priority, since streaming may already cover the case."
serve_quando: ["\"The net doesn't fit in RAM on my single machine.\""]
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

mmap-based `Net` for single-node giant nets. Pending. Platform-specific complexity may not be worth it if the DONE streaming approaches cover the same use case.
