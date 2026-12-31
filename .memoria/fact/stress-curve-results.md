---
type: fact
description: "The D-014 stress-curve campaign ran (two datasets dated 2026-05-15, `ep_annihilation` only, N up to 10^7); the dense allocation wall shows at N = 10^7, and W=8 rows there are tainted by the F4 empty-Net fallback."
sources: [{ resource: "90037db:docs/roadmap.md#L92-L125" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:27Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

TASK-0700..0707 built the infrastructure. TASK-0708 was planned to produce `reproduce_article/results/locked/v2_stress_curve_<DATE>/`: per `(workload, env, W)`, the N at which each sequence aborts and the failure mode (`StopReason::WallTimeExceeded` / `MemoryExceeded` / `Oom`). Methodology: `docs/benchmarks/campaigns/stress-curve.md`.

The results are in the repository, for `ep_annihilation` only:

- `reproduce_article/results/locked/v2_stress_curve_2026-05-15_optC/`: in-process.
- `reproduce_article/results/locked/v2_stress_curve_2026-05-15_docker/`: in-process plus the Docker arm (`raw/docker_tcp.csv`, a different schema from `raw/in_process.csv`; `aggregated.csv` is a copy of the in-process file only).

What they show:

- Docker arm: N = 3162278 completes; N = 10^7 fails for W = 1, 2, 4 and 8 with `DenseAllocationExceedsThreshold` (see `raw/docker_ep_annihilation_<W>_10000000.stderr`).
- In-process arm: no row has a `stop_reason`, so no abort was recorded up to N = 10^7, the campaign's cap.
- Caveat in the docker `MANIFEST.md`, F4 empty-Net silent fallback (`partition/helpers.rs:699`): rows where `total_interactions < input_size` at high N x W (notably N=10^7 x W=8) indicate the fallback path. Both folders have it: those rows report 7500000 interactions and still say `correct=true`, so do not read them as valid results. The review the MANIFEST cites is now at `docs/_archive/reviews/partition-empty-net-fallback.md`.

Roadmap §2.16 still says the run is pending; it was to be amended with `N_max ± noise` per cell after the run, and has not been.
