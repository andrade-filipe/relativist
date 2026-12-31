---
type: decision
description: "Agent PRs come from a machine account (not a GitHub App); the 2026-12-18 decision had the maintainer review and merge them without admin bypass, a merge rule in force only until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L39-L84" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:48Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Decided by the maintainer (D2, 2026-12-18): agent PRs come from a machine account, which the maintainer creates; the maintainer reviews and merges them without an admin bypass. A GitHub App would have been the default only with an organization. The choice affects who opens agent PRs, what CODEOWNERS review means and where the agent's token lives.

Maintainer-only merging into develop was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, and `main` and what cannot be undone still wait for the owner.
