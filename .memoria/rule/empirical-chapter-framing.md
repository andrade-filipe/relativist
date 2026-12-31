---
type: rule
description: "Present localhost v2-post-D012 (1.4–2.1× v1) as an upper bound on protocol overhead, headline ep_5M and dual_22 (not condup), show no strong-scaling speedup curves, use only the v2_post_d012 baseline and drop sequential mips_mean."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L262-L290" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:55Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Verdict (2026-05-05, post-D-012): **DEFENSIBLE**. `v2_post_d012_baseline_2026-05-05/` is publishable. The earlier "WITH CAVEATS" came from RF-04/05/07, all closed in D-012. The remaining caveats are explainable and shared with v1: RF-01 (transport CPU cost), RF-02 (condup floor), RF-06 (negative scaling on a single host).

1. Frame the localhost slowdown as protocol-overhead measurement, not a performance comparison. v2-post-D012 is 1.4–2.1× v1 wall time; state this as the upper bound on v2's overhead without bandwidth scarcity. Project to LAN/WAN with RF-03's 42% byte savings and the break-even calculation in §4 of the analysis.
2. Lead with the per-component decomposition. Sample: ep_500k w=1 round 0, wall 0.460 s = partition 0.001 + compute 0.101 + merge 0.041 + network 0.392 + ~0.025 framing/orchestration; 85% of round time is network on localhost. This is the empirical signature ARG-006/007 require. Caution: the listed parts add to more than 0.460 s, so check the raw data before quoting them. They overlap: the coordinator's network timer also runs while it waits for the worker to compute (`relativist-core/src/protocol/coordinator.rs:1009-1014`), so the 85% is not pure wire time.
3. Use the canonical baseline `v2_post_d012_baseline_2026-05-05/`. The d011 baseline is historical only: its instrumentation columns are zeroed (RF-04/05/07 era).
4. Drop sequential-mode `mips_mean` from every TCC table that uses this baseline: it is 0 there because `reproduce_article/scripts/bench_docker_v2.sh` writes sequential rows with hardcoded 0 interactions and 0.0 mips (line 536) and leaves the summary at 0.0 (lines 549-554). The analysis blamed `total_interactions` not being wired in `reduce_all`, but the code counts it (`relativist-core/src/reduction/engine.rs:128`) and `measure_sequential` computes `mips` from it (`relativist-core/src/bench/suite.rs:393-420`). Distributed `mips_mean` is publishable (0.002–1.261 MIPS across the 32 TCP slots).
5. Do not lead with `condup_expansion`: at small N it is dominated by fixed costs (RF-02). Use ep_5M and dual_22 for headline numbers.
6. Do not present strong-scaling speedup curves: on a single host, w=8 is slower than w=1 in both v1 and v2 (RF-06). Frame parallelism gains as a Phase 3 LAN goal, not a Phase 2 localhost result.
7. Cite the v2 fix bundles as correctness and measurement improvements. RF-08 and the D-012 closures are first-order findings: v2-post fixed two latent bugs v1 never detected (D-011) and restored instrumentation lost in the v2 refactor (D-012). Wall-clock cost is second-order and recoverable on WAN.

The baseline suffices for the chapter as a localhost control plus protocol-overhead decomposition. A full speedup demonstration needs Phase 3 LAN on two axes: axis 1 bincode+delta, axis 2 zero-copy+delta.
