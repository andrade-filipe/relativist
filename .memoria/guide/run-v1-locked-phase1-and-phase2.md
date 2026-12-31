---
type: guide
description: "Run `bench_phase1_locked.sh`, validate zero `correct=false` and all 12 benchmarks, and only then run `bench_phase2_locked.sh`; aggregated CSVs are rewritten on rerun, and a failed Phase 2 rep becomes a `false` row without stopping the driver."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/v1-local-baseline.md#L79-L143,L144-L243" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:28Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Run from `codigo/relativist`, appending output and start/end timestamps (`date '+%Y-%m-%d %H:%M:%S %z'`) to `/tmp/v1_baseline.log` with `tee -a`.

**Phase 1 (4–6 h):** `bash reproduce_article/scripts/bench_phase1_locked.sh`. 12 benchmarks, `local` mode (no Docker), 10 reps, plus a strict-BSP pass for `cascade_cross` and `dual_tree`. It prints one line per benchmark, e.g. `[HH:MM:SS] LENIENT ep_annihilation (workers=1,2,4,8 reps=10)`. Writes `phase1_{lenient,strict}_{detail,rounds,summary}.csv` and `raw/phase1/` logs. It is idempotent over individual `raw/*.log`, **not** over the aggregated CSVs (rewritten at the end).

**Validate before Phase 2** (files in the locked folder):
- `awk -F, 'NR>1 && $6=="false"' <file> | wc -l` is 0 for both `phase1_lenient_detail.csv` and `phase1_strict_detail.csv`.
- `wc -l` on both detail and both summary CSVs.
- Column 1 of `phase1_lenient_summary.csv` (`sort -u`) lists cascade_cross, church_add, church_mul, condup_expansion, dual_tree, ep_annihilation, ep_annihilation_con, ep_annihilation_dup, erasure_propagation, mixed_net, tree_sum, tree_sum_balanced.

On any failure, check `raw/phase1/<bench>.log`, fix, and rerun all of Phase 1: losing 4–6 h is cheaper than a contaminated snapshot.

**Phase 2 (1.5–3 h):** first `docker info`, no `relativist-*` containers in `docker ps`, `docker system prune -f`, optionally `docker compose build worker coordinator`. Then `bash reproduce_article/scripts/bench_phase2_locked.sh`: 8 `(benchmark × size)` combos over TCP-localhost, 10 reps × 4 worker counts plus 8 native sequential baselines (40 datapoints). For each rep it runs `docker compose up --abort-on-container-exit --exit-code-from coordinator` under `timeout`, then parses `metrics.json`. The campaign document describes `docker compose up -d` → `docker wait coordinator` instead, but that mitigation of the shutdown race ([limitations.md L7](../../docs/benchmarks/limitations.md#l7)) is in `bench_docker_resume2.sh`, not in this driver.

**Validate Phase 2:** zero `$6=="false"` in `phase2_detail.csv`; 401 lines (8×10 sequential + 8×4×10 Docker + header; the campaign document says 329, counting one row per sequential baseline, but the script writes one per repetition and the frozen file has 401); `phase2_summary.csv` 41 lines; 8 unique `bench_size` pairs (columns 1 and 2).

A rep that hits the 1800 s timeout or fails does not stop the driver, despite `set -e`: the exit code is captured, the log says `FAILED (exit=N)`, a `false` row goes to `phase2_detail.csv` and the loop continues. `raw/phase2/metrics_<bench>_<size>_w<w>_r<rep>.json` is copied only for reps that exit 0 and produce metrics, so a failed rep leaves none. Rerunning only that config means editing the driver; if short on time, rerun all of Phase 2.
