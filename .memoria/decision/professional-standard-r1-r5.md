---
type: decision
description: "GitHub Issues/Projects upstream, agnostic evals, CodeRabbit public and PR-Agent private, standard in `andrade-filipe/.github`, baseline measured first (2026-12-17)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L93-L143" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

From the decision log `2026-12-17-padrao-profissional-grelha.md`:

- **R1:** upstream is GitHub Issues + GitHub Projects (one user-level Project for all repos; one public Project for Relativist).
- **R2:** evals are harness- and model-agnostic; cost is decided per run.
- **R3:** AI review is CodeRabbit on public repos, PR-Agent (own key, any model) on private repos.
- **R4:** the executable standard lives in `andrade-filipe/.github` (reusable workflows, templates, configs).
- **R5:** measure the baseline locally before planning (done, §3 of the design).

Planner's calls (overridable): human merge stays; autonomy climbs per change class with eval evidence; Markdown in the repo is the knowledge source, a generated graph serves agents, Starlight serves humans; English for everything in this repository.

Human merge into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

In that design, P5, P9, P18 and P19 are numbers in the maintainer's private list of principles; each citing sentence states what it asks for.
