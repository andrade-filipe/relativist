---
type: rule
description: "A check must print how much it examined next to the expected number and fail on a seeded bad case, or it may pass because it looked at nothing."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L189-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Each check prints the amount examined beside the expected number and fails on a seeded bad case (W3 tasks 1, 8–13, 16–18, 21).
