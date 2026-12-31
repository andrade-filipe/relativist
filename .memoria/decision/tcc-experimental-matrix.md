---
type: decision
description: "The TCC campaign runs 9 benchmarks at 3–5 curated sizes, workers 0/1/2/4/8 (0 = sequential reference), Local and TcpLocalhost, ~2,700 datapoints."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L12-L54,L55-L89,L90-L146,L147-L204" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Source: `docs/benchmarks/DATA-COLLECTION-PLAN.md` v1.1 (2026-04-09, Active). It bridges SPEC-09 and article Sections 4.6/5 and is not a spec: no new requirements, no override. Cross-references: SPEC-09, SPEC-08, SPEC-01 (G1), ARG-001 (P1-P6).

`workers=0` is `Sequential` mode (pure `reduce_all`, SPEC-09 R23), run only with 0 workers and the reference for all speedups. `Local`, `TcpLocalhost`, `TcpNetwork` need workers ≥ 1.

Sizes are 3–5 per benchmark instead of SPEC-09 §4.7's 7 (that matrix: 5 reps, ~4,200 datapoints): smallest (overhead-dominated), mid-range (break-even), largest practical (scaling). Tractable in one campaign day, far above the Haskell prototype's ~110 datapoints.

Each row: workers 0,1,2,4,8; Seq, Local, TcpLH; 10 reps. Datapoints = sizes × (1 + 4 workers × 2 modes) × reps.

| Profile | Benchmark | Sizes | Datapoints |
|---|---|---|---|
| A, embarrassingly parallel | EP-ERA | 1K, 10K, 100K | 270 |
| A | EP-CON | 1K, 10K, 50K | 270 |
| A | EP-DUP | 1K, 10K, 50K | 270 |
| B, expansion/collapse | CON-DUP | 50, 100, 1K, 5K | 360 |
| B | MixedNet | 50, 100, 1K | 270 |
| C, sequential dependency | DualTree | depth 6, 8, 10, 12, 14 | 450 |
| C | ErasureProp | 50, 500, 5K | 270 |
| Data-bound | TreeSum | 16, 64, 256 | 270 |
| Data-bound | TreeSumBal | 16, 64, 256 | 270 |

Totals: A 810, B 630, C 720, data-bound 540. The plan is internally inconsistent: its prose says the reduction gives ~1,500 datapoints (~14× the prototype), while the tables sum to ~2,700.

- EP-CON/DUP stop at 50K because auxiliary-port reconnection adds overhead.
- Profile A is ideal: independent redexes, 1 round, 0 border redexes; expect near-linear speedup at large sizes.
- CON-DUP is the TCC's primary focus; the prototype has only 4 TCP datapoints for it (AC-005). Its 4 sizes characterize the break-even curve.
- MixedNet exercises all 6 rules; it is Profile B because of CON-DUP cascades.
- DualTree: 5 depths for granular scaling curves; depth 14 = 32,766 agents, at least 14 rounds.
- ErasureProp tests a sequential cascade of CON-ERA/DUP-ERA rules.
- Profile C is reported honestly: distribution slows it down.
- TreeSum sizes overlap the prototype's; it uses a pragmatic encoding (limitation documented in article Section 5.3).
