---
type: guide
description: "Compare two campaigns by paired per-task bootstrap; below `--min-tasks` paired tasks (default 20) the verdict is always `inconclusive`, and a trial without a result fails the primary metric."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L168-L211" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`uv run shared/stats.py compare <A> <B> [--metric <name>] [--min-tasks 20] [--seed 20261219] [--resamples 10000]`

- Reads every trial result in two Harbor job folders and pairs by task. Primary and secondary metrics are defined in the private repo.
- Prints counts: tasks A, B, paired, trials per arm, trials without a result.
- Per-task mean over trials; Δ = mean over paired tasks of (B − A). Bootstrap resamples paired differences with replacement using `random.Random(seed)`; CI = 2.5/97.5 percentiles.
- Primary verdict: `better` (CI low > 0), `worse` (CI high < 0), else `inconclusive`; also `inconclusive` whenever paired < `--min-tasks`.
- Secondary metrics: same Δ/CI, words `regression` / `no-regression` / `inconclusive`.

Test cases: clear win, clear loss, noise, partial overlap, unequal trials, missing reward, big win on 5 tasks → `inconclusive`, determinism (same seed → identical stdout).
