---
type: fact
description: "On ep 500k w=1 round 0, v2 sends 42% fewer bytes than v1 (30% fewer counting both directions) thanks to the delta protocol."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L141-L162" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`rounds.csv`, ep_anni 500k w=1, round 0:

| | bytes_sent | bytes_received | total |
|---|---|---|---|
| v1 | 41,000,069 | 153 (one-way burst) | ~41 MB |
| v2 | 23,802,364 | 4,887,587 (two-way) | 28.7 MB |

The "42% fewer" figure is bytes sent; the total is 30% lower.

Why: the coordinator no longer pushes the full final state every round, and workers send only deltas back instead of just acknowledging (`apply_pending_commutation` echoes locally, not over the wire). v1 was effectively a half-duplex shout.

The analysis calls this the headline finding of the TCC's empirical chapter.
