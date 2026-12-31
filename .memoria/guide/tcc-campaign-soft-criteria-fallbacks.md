---
type: guide
description: "Each soft target has a pre-agreed fallback to report if missed: break-even, bootstrap CIs, Haskell table, figures, CV < 0.10 and ≥ 60 LAN datapoints."
serve_quando: ["I'm about to run an experiment and must decide beforehand what to report if a target is missed."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L678-L729" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Target | If missed |
|---|---|
| Profile A break-even: speedup crosses 1.0 between smallest and largest size | "break-even below minimum tested size" |
| Profile B break-even: CON-DUP crosses 1.0 | "overhead dominates at all tested sizes" or "speedup at all tested sizes" |
| Non-null `*_ci95_lo`/`*_ci95_hi` for all timing metrics | use min/max as bounds |
| Tab 3 filled for all shared benchmarks | "N/A" if the Haskell prototype cannot run |
| All 10 Section 5 figures/tables producible | remove the figure and explain in Section 5.3 (Limitations) |
| `wall_clock_std / wall_clock_median` < 0.10 | investigate noise; re-run with better isolation |
| At least 60 physical-machine TcpNetwork datapoints | report TcpLocalhost only; note in limitations |
