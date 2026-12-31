---
type: decision
description: "Compare Relativist with the Haskell prototype only by trends, never absolute times: interpreted lazy O(N²) findRedexes vs compiled O(1) redex queue."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L55-L89" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

SPEC-09 R43-R45 compares shared benchmarks at shared sizes; article Section 4.6 does not say how to present it. Compare trends (speedup direction, break-even behavior, overhead profile shape). Absolute times are scientifically meaningless: Haskell is interpreted with lazy evaluation and O(N²) `findRedexes`, Rust is compiled with an O(1) incremental redex queue. Present as a trend-comparison table (Tab 3 of Section 5).
