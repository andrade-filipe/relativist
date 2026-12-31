---
type: fact
description: "Simulation says 20 tasks × 5 trials detect +17 pp at 80% power and +9 pp needs ~100 tasks, so add tasks (start ~30) rather than trials."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L226-L257" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

From the research's simulation (assumptions stated there): 20 tasks × 5 trials detect a +17 pp change with 80% power; +9 pp needs ~100 tasks. **More tasks beat more trials.** Start at ~30 and grow by replaying new commits.
