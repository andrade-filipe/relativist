---
type: rule
description: "Partly out of date, open the note: Human merge behind mandatory gates was the plan until 2026-12; now GitHub merges into develop once required checks and an automatic review pass, while main and irreversible actions still wait for the owner."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L10-L63" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
**Since the switch to `AGENTS.md`:** A workflow with a daily `schedule`, `tasks.yml`, now hands the model token to the shared `line-task.yml` to run the cards in `automations/`, so the guard against spending model tokens on `schedule` is no longer built into the workflows, although this tree has no card yet (.github/workflows/tasks.yml).

"Only the maintainer merges into develop" was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, and `main` and what cannot be undone still wait for the owner.

- As designed (2026-12-17): every PR passes mandatory quality gates (deterministic first, AI review second), then a human merges.
- "Merge stays human" and "autonomy grows per change class, only with eval evidence" were both planner's calls that the maintainer may override.
- Anti-goal: gates the maintainer bypasses as admin by habit. Measured on 2026-12-17: 28/28 PRs merged without review.
- Cost guard: no workflow spends model tokens on `schedule` or on untrusted events.
