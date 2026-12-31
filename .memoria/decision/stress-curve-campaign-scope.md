---
type: decision
description: "D-014 sweeps N from 10⁴ to 10⁹ agents to characterise where Relativist stops scaling and how it fails; it does not try to remove that wall."
sources: [{ resource: "90037db:docs/benchmarks/campaigns/stress-curve.md#L12-L65" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Why: ARG-001 holds for terminating nets in a deterministic environment, but `v1_local_baseline` and `v2_post_d012_baseline_2026-05-05` only reach N=5,000,000 agents. v2 (SPEC-21 streaming, SPEC-22 arena, SPEC-19 delta) was designed to scale and nothing in the record proved it did.

It characterises the wall and the failure mode there (wall-time, RAM exhaustion, OOM-killer). Pushing the wall is the streaming-reduction follow-up (ROADMAP §2.16); this campaign supplies the evidence that it is needed.

- Workloads: `ep_annihilation`, `dual_tree`, `condup_expansion`
- Envs: `in_process`, `docker_tcp`
- Workers: 1, 2, 4, 8
- N: 11 points, ×√10, 10⁴ to 10⁹
- Reps: 5 per (workload, env, W, N)

Upper bound 3×2×4×11×5 = 1320 datapoints. StopRule (TASK-0701) aborts each (workload, env, W) sequence at the first N breaching the wall budget, RAM gate or OOM signature. Estimated 7–8 hours overnight on a workstation with ≥ 16 GiB RAM.
