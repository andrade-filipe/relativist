---
type: guide
description: "Each W3 package was to be gated once against the baseline (300 runs); \"better\" merges, \"worse\" or a secondary regression does not. The mandatory evals gate was retired in 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L414-L451" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

A harness change having to pass the evals gate was the rule until 2026-12, when it was retired; the procedure below remains how to run it.

Comes after the baseline. 30 tasks × 5 trials × 2 arms = 300 runs per package, unless decision 13 changes the design.

1. Before the cost is shown: both arms name the same base commit, and the leak check (Task 1) ran again on this package.
2. An agent shows the cost. The maintainer approves and runs. The statistics script gives the verdict; secondary metrics are judged apart.
3. *Better* → merge. *Worse*, or a regression in a secondary metric → do not merge; split the package. *Inconclusive* → decision 5.

Expect *inconclusive* often: 20 tasks × 5 trials detect only about +17 points (design §7.2), 30 × 5 about +14 to +15 (an estimate; see the plan's "What each size can see").

P2 also needs every task kind approved (decision 14) and the design's own condition for S2 met (§7.7).

Done when the package PR shows verdict, interval, variant commits and cost, and is merged or closed.
