---
type: rule
description: "Publishable results require zero G1 failures, all three CSVs, data from all 9 benchmarks, about 2,500+ datapoints, explained speedup per profile and the DualTree slowdown shown."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L647-L677" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. `correct` is `true` on every row of `detail.csv` (SPEC-09 R4-R5, SPEC-01 G1).
2. `detail.csv`, `rounds.csv` and `summary.csv` exist and parse (R39-R42).
3. Speedup trend analyzed and explained per profile in `summary.csv` (Phase 1 found none above 1.0 with 2+ workers).
4. DualTree with workers > 1 has speedup < 1.0, expected from AC-005; it demonstrates honest reporting.
5. All 9 benchmark IDs appear in `detail.csv` (R8-R17).
6. `detail.csv` has at least ~2,500 rows.
