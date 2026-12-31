---
type: decision
description: "The default branch stays `main` (public face: README, releases, social preview); a mistaken PR into `main` is rejected by `branch-policy` with a request to retarget `develop`."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L147-L201,L260-L281" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
status: deprecated
superseded_by: "../decision/default-branch-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The default branch is now `develop`, so new PRs aim at it and the repository homepage renders its README (`docs/MAINTAINER-GITHUB-SETUP.md` §4.4).

Contributors who open a PR into `main` get an automatic, explained rejection telling them to retarget `develop`.

Alternative, allowed but not recommended: set `develop` as default for zero friction on PR targets; the repository homepage would then render `develop`.
