---
type: fact
description: "Estimated: the eval gate sees only changes of about 14–18 points (80% power), so \"inconclusive\" is the likely verdict and it mostly stops large harm."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L154-L188" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Estimates, not simulations; only the first row comes from the design (§7.2).

| Tasks × trials per arm | Runs per arm | Smallest change at 80% power | Scaling |
|---|--:|---|---|
| 20 × 5 | 100 | ~17 points | design simulation |
| 30 × 5 (option 13 A) | 150 | ~14–15 | 17×√(20/30)=13.9; a curve through 17 at 20 tasks and 9 at ~100 gives 14.5 |
| 30 × 3 (13 B, C) | 90 | ~14–18 | low: all noise between tasks, trials irrelevant; high: all between runs, 17×√(100/90)=17.9 |

Slimming files will rarely move results that much. With a 95% interval, a harmless package passes "not worse by more than X" 80% of the time only when X is about the table figure. A smaller X needs more tasks, not more trials.
