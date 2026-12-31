---
type: idea
description: "Replace the O(N) merge with an O(border_changes) one; not a distinct module yet, partly covered by D-005's delta protocol."
serve_quando: ["\"Merge time grows with the whole net although only the border changed.\""]
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Reconcile only border state. Companion to §2.26 (deltas on dispatch); together they move c_o/c_r toward the §2.40 stateful-workers projection.
