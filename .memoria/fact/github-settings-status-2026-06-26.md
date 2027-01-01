---
type: fact
description: "As of 2026-06-26 protections, tag ruleset, fork approval, read-only token and scanning were verified on; private reporting, About, Discussions, community standards and a co-owner were still open."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L260-L281" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Verified applied:
- `branch-policy` required on `main` and `develop`, both protected (1 approval, `dismiss_stale`, `require_last_push_approval`, `Check, Lint, Test, Build` and `validate` strict, conversation resolution, linear history, no force push or delete, enforce-admins OFF).
- `v1-feature-complete` locked; `v*` tags admin-only.
- Fork PR workflows require approval for all outside collaborators (Settings → Actions).
- Default workflow token read-only (`actions/permissions/workflow`).
- Secret scanning, push protection, Dependabot security updates on.
- Default branch `main`; sidebar shows Apache-2.0.

Not done:
- Private vulnerability reporting (confirm in Settings → Code security).
- About: description, topics, optional website; upload social preview.
- Discussions (optional).
- Community Standards all green.
- Future: add a co-owner to `CODEOWNERS`, after which code-owner review can be required without deadlocking the maintainer's PRs.
