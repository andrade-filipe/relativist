---
type: rule
description: "Partly out of date, open the note: Branch from develop and open the PR into develop; only develop, release/* and hotfix/* may target main (enforced by branch-policy)."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112,L113-L121" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** branch-policy only informs and does not block; what refuses a pull request aimed at the wrong branch among the required checks is line / guard (.github/workflows/branch-policy.yml).

Branch from `develop` and PR into `develop`. Only `develop`, `release/*` and `hotfix/*` may target `main`; the `branch-policy` check enforces it. The branch model is in `CONTRIBUTING.md`.
