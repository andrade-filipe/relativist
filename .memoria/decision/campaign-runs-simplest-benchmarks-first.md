---
type: decision
description: "Run a benchmark campaign in order of increasing complexity, so that an interrupted campaign has already collected the most informative data."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L467-L590" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Order in the data collection plan:

1. Profile A, embarrassingly parallel: EP-ERA (largest, most data), EP-CON, EP-DUP.
2. Profile B, expansion with collapse: CON-DUP (primary focus), MixedNet.
3. Profile C, sequential dependency: DualTree, ErasureProp.
4. Data-bound: TreeSum, TreeSumBal.

Reason: the simple benchmarks are the most informative and are secured first.
