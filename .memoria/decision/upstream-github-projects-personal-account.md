---
type: decision
description: "Planning lives in GitHub Projects under the maintainer's personal account, not an organization; revisit only if merge queue, App-owned Project automation or org-wide rulesets become necessary."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L39-L84" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:48Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Central upstream (cards, tasks, planning) for all the maintainer's own projects: issues per repo plus one user-level Project aggregating all (R1). Stay personal (D1, maintainer, 2026-12-18); no transfer while PRs are open, reversible later.

**Personal means**
- Issue types/fields are GA on personal repos since 2026-11-11, so they are no longer an org advantage.
- Project automation uses a **classic PAT** (GitHub's docs recommend an App only for org projects).
- No merge queue (already out under GitFlow-lite).

**Rejected: free organization.** It would allow an App to own Project automation and org secrets, and merge queue on public repos. A transfer moves the Pages URL (`andrade-filipe.github.io/relativist` → `<org>.github.io/relativist`, not redirected).
