---
type: guide
description: "After a campaign, get summary.csv from `relativist bench --csv-summary` (the planned compute_summary.py and plot_results.py are not in the repository), run the Haskell baseline, plot with your own script, check success criteria and record the environment again."
serve_quando: ["The benchmark runs have finished and I need to turn raw CSVs into the article's statistics and figures."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L591-L646" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:11:13Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The plan of 2026-04-09 named two scripts, `scripts/compute_summary.py` and `scripts/plot_results.py`. Neither is in the repository, so steps 1 and 3 say what exists instead.

1. Summary. Planned: `python scripts/compute_summary.py results/detail.csv results/summary.csv` (computes medians, CIs and all derived columns). In place: `relativist bench` writes the file itself with `--csv-summary results/summary.csv`, in the same run that writes `--csv-detail` and `--csv-rounds`. It has mean, std, median, min, max and cv of the wall clock, plus the means of mips, speedup, efficiency and overhead ratio. It has no CI columns; compute those from `detail.csv`.
2. Run the Haskell prototype on the shared benchmarks.
3. Figures. Planned: `python scripts/plot_results.py results/summary.csv results/rounds.csv results/figures/`. In place: no general plotting script; the only Python scripts are `plot_stress_curve.py` and `cv_triage.py`, in `reproduce_article/scripts/`.
4. Verify all success criteria.
5. Record the environment again (date/time, `uptime`, anomalies).
