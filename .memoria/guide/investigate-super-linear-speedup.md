---
type: guide
description: "If Relativist shows super-linear speedup, suspect cache fit, arena locality or sub-1 ms timing noise, and document the finding in Section 5 either way."
serve_quando: ["A speedup above the worker count shows up in my results and I need to know whether to believe it."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L342-L400" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The Haskell prototype's effect on EP-ERA came from `findRedexes` scanning all wires (O(N²) total; O(N²/K²) once split into K partitions). Relativist's incremental redex queue (SPEC-02 R17, O(1) amortized) removes it, so about K is expected.

Likely causes if it appears anyway:
1. Smaller partitions fit entirely in L1/L2.
2. Smaller arenas have better allocation locality.
3. Timer granularity dominates runs under 1 ms.

Record the investigation in Section 5 whatever the outcome.
