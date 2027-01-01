---
type: guide
description: "`bench_docker.sh` runs Phase 2 end to end and writes `reproduce_article/results/phase2_*.csv` (401 detail lines), with skip flags, resume scripts for failed configs and a manual single-config compose recipe for debugging."
sources: [{ resource: "90037db:docs/benchmarks/phase-2-docker.md#L12-L103" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:28Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:53Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Coordinator and workers run in containers on one machine (loopback): full BSP over TCP, isolating algorithm and protocol cost from the physical network.

Needs: Docker Desktop running (`docker info`), `docker-compose.yml` at the repository root (the source's `codigo/relativist/` is this repository's submodule path inside the TCC repository), `target/release/relativist`, `python3`.

`bash reproduce_article/scripts/bench_docker.sh` builds the `relativist-worker` and `relativist-coordinator` images, generates each input once, measures native sequential baselines per size, runs warmup + reps per `(benchmark, size, workers)`, checks G1 by comparing the `Agents` and `Redexes` counts from `inspect` (sequential vs distributed) and writes `reproduce_article/results/phase2_{detail,summary,rounds}.csv`. Flags: `--dry-run` (plan only), `--skip-build`, `--skip-sequential` (skips the native baselines; the source says it reuses the earlier ones, but the script sets every baseline to the placeholder `1.0`, so speedup and efficiency from that run are not valid).

**Debug one config:**

```bash
relativist generate ep-annihilation-con -n 500000 -o data/bench_ep_500000.bin
cp data/bench_ep_500000.bin data/input.bin
rm -f data/output.bin data/metrics.json
NUM_WORKERS=4 docker compose up --abort-on-container-exit --exit-code-from coordinator --scale worker=4
cat data/metrics.json
relativist inspect -i data/output.bin
docker compose down --remove-orphans
```

This form is exposed to the L7 shutdown race; if artifacts are missing, use `up -d` + `docker wait`.

**Resume:** `bench_docker_resume.sh` and `bench_docker_resume2.sh` in `reproduce_article/scripts/` show how to rerun only failed configs; in `bench_docker_resume2.sh`, trim the `CONFIGS` array to the pending ones (`bench_docker_resume.sh` has its config hardcoded).

**Validate** (full run, no `--skip-sequential`): 0 rows with `$6=="false"` in `reproduce_article/results/phase2_detail.csv`; 401 lines there (8×10 sequential + 8×4×10 Docker + header; the source says 329, but the script writes one row per sequential repetition); 41 in `phase2_summary.csv` (8 + 32 + header); 8 `bench_size` combos. Next: [Phase 3 LAN](../../docs/benchmarks/phase-3-lan.md), `t_network = t_lan - t_localhost`.
