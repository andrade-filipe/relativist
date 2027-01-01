---
type: fact
description: "Listed open on 2026-05-05, none blocking v0.20.0-pre.1: sequential MIPS (zeros come from the bench script, not `reduce_all`), condup setup timing (the scripts time it in neither mode), a real TCP path in `bench` (still missing), a `cfg(debug_assertions)` audit and the LAN run."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L291-L302" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:55Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **D-012-FU-SEQ-MIPS** (LOW, cosmetic): give sequential rows a non-zero `mips_mean` (RF-07, seen in `v2_post_d012_baseline_2026-05-05`; distributed is fine). The analysis asked to wire `total_interactions` in `reduce_all`, but the code already counts it (`relativist-core/src/reduction/engine.rs:128`) and uses it for sequential `mips` (`relativist-core/src/bench/suite.rs:393-420`). The zeros come from `reproduce_article/scripts/bench_docker_v2.sh`, which hardcodes them in the sequential rows (line 536) and leaves the summary at 0.0 (lines 549-554).
- **D-011-FU-CONDUP** (LOW, known floor effect, RF-02): is `con_dup_expansion(N)` setup timed in sequential but not in distributed mode? The bench scripts time it in neither: `relativist generate` builds the net before any timer starts (`bench_docker_v2.sh:519-532`, `bench_docker.sh:346-363`).
- **TASK-0620** (MEDIUM, deferred, QA-D012-003): the bench subcommand has no real TCP path, which affects path resolution in `bench/suite.rs`. The analysis described it as a hardcoded `Mode::Local`; `measure_grid` now writes `mode: params.mode` (`relativist-core/src/bench/suite.rs:592`), but only the row label follows the requested mode: it still always runs the in-process `run_grid`.
- **TASK-0621** (MEDIUM, deferred, QA-D012-011): audit `cfg(debug_assertions)`; TASK-0617 fixed 4 instances, there may be more.
- **LAN run plan, Phase 3** (spec cross-reference; RF-03, §4 and §6 framing point 2 of the D-011 analysis): run axis 1 (bincode+delta) and axis 2 (zero-copy+delta) with the restored instrumentation, to feed the c_o/c_r empirical signature with per-component decomposition.

None blocks the v0.20.0-pre.1 LAN testing pre-release. TASK-0620/0621 were deferred from D-012 closure as separate hardening work.
