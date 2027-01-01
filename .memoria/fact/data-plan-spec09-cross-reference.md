---
type: fact
description: "The data collection plan's Appendix A maps SPEC-09 requirements R1–R49 to its sections."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L678-L729" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| SPEC-09 | Topic | Plan section |
|---|---|---|
| R1-R2 | benchmark binary and trait | implementation, not in the plan |
| R3-R5 | sequential baseline, G1 per datapoint | 9.3 |
| R6 | CLI parameters | 9.2 |
| R8-R17 | 9 mandatory benchmarks | 3 |
| R18-R20 | BenchmarkResult, derived metrics | 4.1 |
| R22-R23 | workers 0,1,2,4,8 | 3 |
| R24-R25 | logarithmic sizes | 3 |
| R26-R27 | 3 execution modes, TcpNetwork | 3, 9.5 |
| R30-R31 | warmup, repetitions (10 + 2) | 2.1 |
| R32-R34 | aggregation, CV warning | 6 |
| R36-R38 | correctness each rep, halt on failure | 9.3 |
| R39-R42 | 3 CSV files | 4 |
| R43-R45 | Haskell comparison | 7 |
| R46-R47 | break-even | 5 (Fig 7) |
| R48-R49 | per-round overhead breakdown | 4.2, 5 (Fig 4) |
