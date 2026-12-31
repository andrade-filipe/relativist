---
type: decision
description: "Relativist uses CodeRabbit for AI review on every PR (free on public repos, informative); PR-Agent is for private repos only."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L39-L84" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L563-L599" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
**Since the switch to `AGENTS.md`:** The AI review that decides a merge is the required `line / review` check, run by a model that did not write the change (`CONTRIBUTING.md`, "Review"); CodeRabbit is only on trial, comments and blocks nothing (`docs/current-phase.md`), and has no effect until its GitHub App is installed (`.coderabbit.yaml`).

R3: CodeRabbit (proprietary app) on public repos, PR-Agent (MIT, own key, any model) on private repos. D4 (maintainer, 2026-12-18): install CodeRabbit on Relativist (W1 plan Task 8). PR-Agent is not used in Relativist (adopted elsewhere, W7).
