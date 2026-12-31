---
type: fact
description: "As of 2026-12-24 commit types, required review and who may target `main` are documented differently from what the workflows and GitHub settings enforce."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Commit types:** `CODING_STANDARDS.md:74` lists 6, `CONTRIBUTING.md:37-38` lists 8, `branch-policy.yml:65` accepts 10 (adds `build` and `revert`).
- **Review:** `CONTRIBUTING.md:50-51` says a PR needs a maintainer review via `CODEOWNERS`. Code-owner review is off and admins can bypass (GitHub settings, read 2026-12-24).
- **Targeting `main`:** `CLAUDE.md:115` says *only* three kinds of branch may. `branch-policy.yml:34-41` exempts Dependabot, and PRs #4, #5 and #6 went that way.
