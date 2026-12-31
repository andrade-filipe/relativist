---
type: rule
description: "Do not lock a stress-curve dataset unless all six sanity checks pass; checks 3 (memory) and 5 (docker network share) cannot be computed from what the script writes today; the orchestrator never commits, the operator does."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L148-L211" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:09Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Audit: read `MANIFEST.md` and run `sha256sum -c checksums.sha256` from inside `reproduce_article/results/locked/v2_stress_curve_<DATE>/`. The checksums cover only `raw/`, not `aggregated.csv` or `MANIFEST.md`. There is no `figures/` to list: plotting was removed from the script on 2026-05-15, and figures are made separately from the CSVs.

`aggregated.csv` is a copy of `raw/in_process.csv` only; the Docker rows are in `raw/docker_tcp.csv`. In-process W=1 runs are recorded there as `mode=sequential`, `workers=0`.

Checks; any failure means stop, do not lock, and file a QA blocker (TASK-0707 family extension):
1. `ep_annihilation` in_process W=1 MIPS plateaus at 10–30 at large N.
2. `ep_annihilation` wall time log-log slope ≈ 1, because an embarrassingly parallel workload should be linear in N.
3. `dual_tree` `vmrss_peak_mb` log-log slope ≈ 1 in N (W fixed) and ≈ -1 in W (N fixed). Not computable today: the column is always written as 0.
4. `ep_annihilation` speedup W=4/W=1 ≈ 2.5–3.5×.
5. `docker_tcp` network_time / wall_time ≈ 30–60% (ARG-004). Not computable today: `aggregated.csv` has no Docker rows, and `raw/docker_tcp.csv` has no network time column. Network time exists only in the per-round CSV, which the script does not request.
6. Every non-sentinel row is correct (column `correct`; the design calls it `all_correct = true` on 100% of rows). Any false blocks the lock: the campaign cannot ship a correctness regression.

The orchestrator does not `git add` or commit. The operator inspects, may add "Known anomalies" to `MANIFEST.md` (the script does not write that section), commits the directory as a separate commit (design doc §10 commit (g)), and approves the merge to `main` after checking the separately made figures for IEEE quality and the data against expectations.
