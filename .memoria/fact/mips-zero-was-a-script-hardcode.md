---
type: fact
description: "mips_mean=0.000 came from a hardcode in bench_docker_v2.sh, not the binary; TCP rows are fixed, sequential rows still read 0.000 because the same script writes zeros there."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L163-L178,L179-L207" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:17:58Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

RF-07: zeroed MIPS (closed for TCP in D-012).

`mips_mean` was 0.000 on all 40 rows of `summary.csv`, v1 and v2. The suspect was an unpopulated `total_interactions` (`detail.csv` appeared all 0).

Actual cause (QA-D012-002, CRITICAL): a Python-in-bash hardcode at `reproduce_article/scripts/bench_docker_v2.sh:283` overrode the binary. The binary flow was already right: `WorkerRoundStats.local_redexes` → coordinator aggregation → `BenchmarkResult.total_interactions` → `mips` in `bench/suite.rs::aggregate`. Pitfall: check the script layer before the binary.

Fix (commit `c439182`): the script recomputes from per-rep `total_interactions`; IT-0618-A4 runs `bench::suite::run_benchmark_suite` end to end and asserts `summary.csv::mips_mean > 0`. TCP rows now range 0.002–1.261 (top: `dual_tree` 20 w=1).

Still open: sequential rows read 0.000, and the cause is again the script. `bench_docker_v2.sh` writes `0,0.0` for interactions and MIPS in the sequential detail rows (line 536) and passes an empty interaction list to `write_summary_row` (lines 549-555), which falls back to 0.0. The analysis and the follow-up `D-012-FU-SEQ-MIPS` (in `docs/_archive/next-steps.md`) blame `reduce_all` for not incrementing the counter, but the current code does count: `measure_sequential` in `bench/suite.rs` computes `mips` from `engine_stats.total_interactions`. It does not affect the distributed analysis, so the baseline is publishable as is.
