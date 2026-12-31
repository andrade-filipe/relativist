---
type: guide
description: "The LAN driver that exists is `bench_phase3_lan.sh`; its summary must match the v2 canonical baseline `summary.csv` (16 columns, order, precision), while compute, network and merge times go in the rounds CSV."
serve_quando: ["I need to automate the LAN campaign and make its output comparable with the localhost baseline"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L527-L549" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:18Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Driver: the Phase 3 doc (2026-06-26) planned `reproduce_article/scripts/bench_phase3_locked.sh` (same structure as `reproduce_article/scripts/bench_docker_v2.sh`); it does not exist. What exists is `reproduce_article/scripts/bench_phase3_lan.sh`, which `docs/reference/next-steps.md` calls ready; the real cross-machine run has not been done.
- Aggregator: `scripts/aggregate_phase3.py` was planned (analogous to the metrics parser in `bench_docker_v2.sh`) and does not exist. `bench_phase3_lan.sh` parses the metrics itself and writes `phase3_detail.csv`, `phase3_summary.csv` and `phase3_rounds.csv` under `reproduce_article/results/locked/v1_lan_baseline/`.
- Output: the summary must be identical in header (16 columns), order and numeric precision to the canonical v2 baseline `summary.csv`, with `mips_mean` populated (D-012 instrumentation). The doc also asks for `compute_time_secs`, `network_time_secs` and `merge_time_secs` there, but the baseline `summary.csv` has none of them: they are columns of `rounds.csv`, and that is where they must be populated.
- State of the harness: its summary and rounds headers already match the baseline, but its `write_summary_row` fixes `mips = 0.0`, so `mips_mean` comes out as 0.000. `bench_docker_v2.sh` already computes it from `total_interactions` and wall clock.
- The doc says the ~400-line SSH script, an Ansible alternative, CV triage and post-campaign steps are versioned in the planned driver and aggregator, so they are not available today; `bench_phase3_lan.sh` expects worker daemons started by hand instead of by ssh. The `run_one()` skeleton, the `BENCH_SIZES`/`WORKER_COUNTS`/`REPS=10` matrix and the per-run validation cycle (spawn workers by ssh → coordinator → collect logs → inspect against reference) were to be frozen in `docs/PHASE3-FINDINGS.md` after both campaigns run; that file does not exist yet.
