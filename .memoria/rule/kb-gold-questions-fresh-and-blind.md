---
type: rule
description: "KB eval questions must be fresh, written from the old specs only and hidden from the node writer; the pilot's 30 are spent because its fixes were written knowing the lost answers."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L308-L352" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Class A in the plan: test material, private until used.
- One agent writes ≥10 questions per cluster from the old specs only, each with answer and source line. The agent that writes the nodes never sees them.
- Done when all six clusters have ≥10 each and a second agent has confirmed every answer in the cited line.
- M5 runs on the last PR of each cluster: one agent answers from the specs, one from the KB, a third grades. Fix a lost answer before the next cluster.
