---
type: fact
description: "The D-014 campaign's code, scripts, docs and locked output live at these paths (TASK-0700 to 0708)."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L12-L65" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:51Z" }
---
Stress-curve components:

| Component | Path | TASK |
|---|---|---|
| Memory probe | `relativist-core/src/bench/memory_probe.rs` | 0700 |
| Stop rule | `relativist-core/src/bench/stop_rule.rs` | 0701 |
| `StressCurveDescriptor` | `relativist-core/src/bench/suite.rs` | 0702 |
| CSV schema (+3 columns: `vmrss_peak_mb`, `vmrss_current_end_mb`, `stop_reason`) | `relativist-core/src/bench/csv.rs`, `bench/mod.rs` | 0703 |
| Orchestrator | `reproduce_article/scripts/stress_curve.sh` | 0704 |
| Plots | `reproduce_article/scripts/plot_stress_curve.py` | 0705 |
| Methodology page | `docs/benchmarks/campaigns/stress-curve.md` | 0706 |
| Integration tests | `relativist-core/tests/d014_*.rs` | 0707 |
| Run and lock | `reproduce_article/results/locked/v2_stress_curve_<DATE>/` | 0708 |

TASK-0703 planned four columns, and the methodology page still says "+4 cols". The fourth, `cv_above_gate`, was dropped by TASK-0720 BUG-006: CV is owned by the bash orchestrator across the 5 child results, not by the per-rep output.
