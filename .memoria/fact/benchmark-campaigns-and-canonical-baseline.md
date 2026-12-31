---
type: fact
description: "The canonical baseline is v2_post_d012_baseline_2026-05-05 (32/32 distributed and 8/8 sequential correct, 10 reps per slot); Phase 1 and Phase 2 v1 also had 0 failures, but the v2 pre-fix baseline had 4 broken slots."
sources: [{ resource: "90037db:README.md#L139-L192" }, { resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:59Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:23:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Canonical: `reproduce_article/results/locked/v2_post_d012_baseline_2026-05-05/` (checksums in its `MANIFEST.md`).
- `all_correct=true` on 32/32 distributed and 8/8 sequential slots, 10 reps each.
- `mips_mean` 0.002 – 1.261 on TCP rows. `network_time_secs` and `compute_time_secs` are populated on 100% of TCP rows (D-012 closed RF-04 and RF-05).

| Campaign | Reps | Wall clock | Failures | Mode |
|---|---|---|---|---|
| Phase 1 | 3,800+ | 11 min 39 s | 0 | in-process, shared memory |
| Phase 2 v1 | 400 | 43 min 42 s | 0 | Docker, TCP localhost |
| Phase 2 v2 post-D-012 (canonical) | 400 | 2 h 8 min | 0 | Docker, TCP localhost |

- The property under test is `reduce_all(net) ≅ run_grid(net, n)`, where ≅ is graph isomorphism modulo ID renaming, but not every data point is checked by full isomorphism:
  - Phase 1 (`v1_local_baseline`): its manifest lists full G1 for everything except `condup_expansion` 10k/50k, which use only the weak count check (`--skip-g1`). That check does not prove identical topology (`docs/benchmarks/limitations.md`).
  - Phase 2 Docker runs, v1 and v2: agent and redex counts from `relativist inspect`, compared with the sequential output.
- Strict BSP matches theory exactly: `cascade_cross(N)` ends in N rounds and `dual_tree(d)` in d rounds (workers ≥ 2).
- v1 frozen reference: `reproduce_article/results/locked/v1_local_baseline/`, reproduced per `docs/benchmarks/campaigns/v1-local-baseline.md`.
- Post-mortem: `docs/analysis/D011-final-baseline-analysis-2026-05-04.md`.
- Other historical directories in `locked/`: `v2_pre_fix_baseline_2026-05-04/` (4 broken slots, which timed out or mis-reduced) and `v2_d011_final_baseline_2026-05-04/` (fix applied, 3 zeroed columns).
- Also in `locked/`, from the D-014 stress-curve campaign: `v2_stress_curve_2026-05-15_optC/` (in-process), `v2_stress_curve_2026-05-15_docker/`, and `v2_stress_curve_TEMPLATE/`, which holds only a `SENTINEL.md` and is not a dataset.
