---
type: fact
description: "Each article claim maps to evidence: locked v1 and v2 baselines, strict-BSP rounds CSVs and `horner_*` under `reproduce_article/`, plus the §2.40 model in `docs/roadmap.md` at the repository root."
sources: [{ resource: "90037db:reproduce_article/README.md#L58-L111" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:54Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Paths are under `reproduce_article/`, except `docs/roadmap.md`, which is relative to the repository root.
- **G1, 0 failures in 4490+ executions:** `results/locked/v1_local_baseline/` and `results/locked/v2_post_d012_baseline_2026-05-05/` (`all_correct=true` on every slot).
- **Strict-BSP rounds** (`cascade_cross(N)=N`, `dual_tree(d)=d`, w≥2): rounds CSVs of `bench_phase1_locked.sh`.
- **c_o/c_r ≈ 2.2** (< 0.5 needed for speedup at w=2): Phase 1 vs Phase 2 paired measurements; analysis in `docs/roadmap.md` §2.40 (repository root).
- **v2 ~30% fewer bytes/round yet slower on localhost:** the v2 locked baseline.
- **Per-component decomposition** (network, compute, merge, framing): its `rounds.csv` and `per_rep_metrics/`.
- **Church/Horner encode→reduce→decode demo:** `horner_*` scripts and `results/horner_demo_*.csv`.
