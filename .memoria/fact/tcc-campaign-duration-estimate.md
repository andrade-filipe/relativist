---
type: fact
description: "The TCC campaign was roughly estimated at 4–5 hours (plan a full day), assuming ~0.01 s per small and ~10 s per large execution."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L678-L729" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Phase | Executions incl. warmup | Time |
|---|---|---|
| Profile A (81 configs × 12) | ~972 | ~30 min |
| Profile B (63 × 12) | ~756 | ~60 min |
| Profile C (72 × 12) | ~864 | ~120 min |
| Data-bound (54 × 12) | ~648 | ~20 min |
| Summary generation | — | ~5 min |
| Haskell (~60 configs × 1) | ~60 | ~30 min |

Depends on hardware, net sizes and the number of grid rounds in multi-round benchmarks (DualTree, CON-DUP).
