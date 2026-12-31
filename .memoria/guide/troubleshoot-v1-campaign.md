---
type: guide
description: "In the v1 campaign, `correct=false` with metrics is a G1 bug (stop), a Phase 2 `FAILED (exit=N)` is a failed run, widespread CV > 0.30 means rerun on a quieter machine, and 2–3× wall-clock means power plan or throttling."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/v1-local-baseline.md#L244-L255" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:28Z" }
---
| Symptom | Action |
|---|---|
| Phase 1 logs `correct=false` (G1 failed) | stop, open an issue, check `raw/phase1/<bench>.log` |
| Phase 2 hangs on a config (1800 s timeout or stuck Docker Desktop) | `docker ps`; for a zombie, `docker compose down --remove-orphans` and rerun Phase 2 |
| Phase 2 logs `FAILED (exit=N)` (non-zero exit from `docker compose up --exit-code-from coordinator`, or no `metrics.json`) | the rep did not finish cleanly: coordinator crash, timeout, or the L7 shutdown race. It gets a `false` row in `phase2_detail.csv` with zeroed measurements, and no metrics are copied to `raw/phase2/`; read the compose output in the campaign log |
| Phase 2 logs `G1 FAILED!` (exit 0, `correct=false`) | redex bug; the rep's `raw/phase2/metrics_*.json` is present |
| CV > 0.30 in several configs (background load) | rerun Phase 1 in a cleaner environment; keeping rows one by one does not fix a systemic pattern |
| Wall-clock 2–3× higher | power plan reverted to Balanced or CPU throttling; check Power Options, let it cool |
| Phase 1 takes > 8 h (`condup_expansion` 10k/50k with full G1) | confirm the driver passes `--skip-g1` at those sizes (default) |
| `manifest.md` badly filled, values lost | `git checkout reproduce_article/results/locked/v1_local_baseline/manifest.md` restores the template |

The campaign document has a `docker wait` exit != 0 row instead; `bench_phase2_locked.sh` never calls `docker wait`.
