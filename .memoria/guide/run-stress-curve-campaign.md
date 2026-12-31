---
type: guide
description: "Run `stress_curve.sh --smoke` first (under 20 min on 8 GiB); only if it passes run the full script, which itself checks only the release binary, a clean tree and docker compose, so run tests, lint and resource checks by hand."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L66-L147,L148-L211" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:17:58Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Before anything, run `cargo build --release`: the script exits if `target/release/relativist` is missing, in smoke mode too.

The campaign page (`docs/benchmarks/campaigns/stress-curve.md`) lists 12 gates for the full run. `reproduce_article/scripts/stress_curve.sh` enforces only 1 and 8 (`--smoke` bypasses both); check the others by hand:
1. `git status --porcelain` empty. Enforced, but only when `git diff` sees a change in tracked files, so untracked files alone do not stop it.
2. `cargo test --release` passes, at or above the release floor.
3. `cargo test` passes, at or above the default floor.
4. `cargo test --features zero-copy`
5. `cargo test --features streaming-no-recycle`
6. `cargo clippy --all-features -- -D warnings`
7. `cargo fmt --check`
8. `docker compose version` (skipped with `--no-docker`). Enforced.
9. RAM ≥ 8 GiB (the page asks for a warning below 16).
10. ≥ 10 GiB free on the output volume (`df --output=avail`).
11. Linux CPU governor not `powersave`.
12. Output directory absent, or `--resume` set and it exists. Without `--resume`, the script appends to an existing `raw/in_process.csv` instead of refusing.

Smoke: `reproduce_article/scripts/stress_curve.sh --smoke` runs `ep_annihilation`, W=2, N=[1000, 10000], 1 rep, 15-minute budget. It writes `MANIFEST.md`, `raw/in_process.csv`, `aggregated.csv` and `checksums.sha256` under `reproduce_article/results/locked/v2_stress_curve_<DATE>/` (override: `--output-dir`). It makes no `figures/*.pdf`: the plotting phase was removed on 2026-05-15, and figures are generated outside the script from the raw CSVs (`plot_stress_curve.py` is kept for that). A non-zero exit is a failed precondition: fix and re-smoke before the overnight run.

Full: the same script without flags (3×2×4 matrix, 5 reps). By default the sweep is capped at N=10^7, which is 7 of the 11 N points; for all 11, set `STRESS_CURVE_N_MAX=1000000000`. The script warns that 10^9 risks running out of memory (~68 GB allocated). The page's ~7–8 h estimate is for the 11-point sweep.

`MANIFEST.md` records: git SHA; `rustc -V`, `cargo -V`; mode (smoke or full); output directory; run time (UTC); `uname`; the `MemTotal` line of `/proc/meminfo`; CPU `model name` from `/proc/cpuinfo`; the raw outputs; a fixed "Known caveats" section; and the file list. Where `/proc` is missing it writes `n/a`; it does not call `systeminfo`.

The page also planned these fields, which the script does not write: bash invocation; total reps; wall clock (HH:MM:SS); median CV; `stop_reason` histogram; and "Known anomalies", to be filled by the operator if `cv_above_gate=true` appeared at unexpected N. That column no longer exists: it was always `false` and was removed (TASK-0720 BUG-006). To judge instability, compute the CV across the 5 reps from the CSV; above 0.05 needs inspection.
