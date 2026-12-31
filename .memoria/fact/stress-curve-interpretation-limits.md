---
type: fact
description: "Stress-curve numbers have set limits: 10⁹ is aspirational (default cap 10⁷), envs compare only by speedup ratio, CV > 0.05 needs inspection but the operator must compute it, cold cache is uncontrolled and macOS is unsupported."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L212-L272" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:12:09Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:38Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- The campaign characterises the scaling wall and does not remove it. Streaming reduction (ROADMAP §2.16) is the follow-up that would push it, and needs this data as input.
- The 10⁹ ceiling is aspirational. By design StopRule sets the real ceiling per `(workload, env, W)`, but `stress_curve.sh` does not act on it: the script caps N at 10⁷ unless `STRESS_CURVE_N_MAX` is raised. `dual_tree` at large N was expected to abort before 10⁹ on workstation hardware.
- `docker_tcp` has more network overhead than the `in_process` baseline, so compare envs by speedup ratios, not raw wall-time differences.
- CV (`stddev/mean`) above 0.05 means instability the operator must inspect before publishing a derived figure. The campaign doc says the bash orchestrator computes it over the 5 reps per `(workload, W, N)`, but `stress_curve.sh` computes no CV or stddev, so the operator has to compute it from the raw rows. The per-row `cv_above_gate` column was removed from writer and plotter schemas: it was always `false` because the in-process runner sees `reps=1` per child (TASK-0720 BUG-006).
- It reuses the `BenchmarkSuite` runner per rep. Per-rep cold cache is not controlled: each child inherits the parent shell's page cache state.
- macOS is out of scope: `MemoryProbe` returns `BenchError::MemoryProbe("macos unsupported")` (TASK-0700).
- The Phase 2 Docker arm needs `docker compose` and the `bench-tcp` profile in `docker-compose.yml`. Without Docker, use `--no-docker` (Phase 1 only).
- The `c_o/c_r` ratio seen in v1 campaigns (~2.2) sets a lower bound on observed parallel speedup. This campaign does not change it, only finds where it stops producing useful data.
