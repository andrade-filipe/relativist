---
type: rule
description: "Never headline a strong-scaling speedup curve: single-host TCP gets slower as workers increase, in v1 as much as in v2."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L179-L207" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:44Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The TCC must not use a strong-scaling speedup curve as the headline graph or metric.

v2-post wall time (s) rises monotonically with workers on every dataset:

| Bench | w=1 | w=2 | w=4 | w=8 |
|---|---|---|---|---|
| ep 5M | 5.7 | 7.4 | 8.0 | 11.8 |
| dual 22 | 3.6 | 6.4 | 7.1 | 8.2 |
| condup 5k | 0.06 | 0.11 | 0.22 | 0.46 |

Causes:
1. The coordinator splits, dispatches, collects and merges for every worker every round: worker cost is parallel, coordinator cost grows serially with W.
2. More workers means more cross-partition borders (T6 perimeter), so more delta payload per round.
3. The i7-1365U has 2 P-cores (HT) and 8 E-cores; w=4..8 spans the P-core boundary, and coordinator and workers compete for cache on one host.

Not a v2 regression: v1 has the same shape (ep 5M 3.17 → 5.04 → 5.55 → 7.26 s). It is workload plus transport on one 12-thread host.
