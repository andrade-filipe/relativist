---
type: fact
description: "Speedup above K with K workers is not expected in Rust, because the Haskell ~K² effect came from O(N²) findRedexes; if seen, investigate it."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L55-L89" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The Haskell prototype (AC-005) shows ~K² speedup because O(N²) `findRedexes` becomes O((N/K)²) per worker. Relativist's O(1) incremental redex queue (SPEC-02 R17) removes that artifact. If speedup > K appears, suspect cache effects (small partitions fit L1/L2), better branch prediction or measurement noise. State the expectation explicitly in Section 5: its absence means more honest measurement, not a regression.
