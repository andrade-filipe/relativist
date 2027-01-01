---
type: rule
description: "Changes go in by PR only: develop integrates, main releases, v1-feature-complete is a frozen archive; branch protection and the branch-policy check enforce it."
sources: [{ resource: "90037db:CLAUDE.md#L1-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

GitFlow-lite: `main` (release), `develop` (integration, where v2 is actively developed) and `v1-feature-complete` (frozen archive). PR-only, enforced by branch protection and the `branch-policy` check. See `CONTRIBUTING.md`.
