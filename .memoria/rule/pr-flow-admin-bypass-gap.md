---
type: rule
description: "Branch from `develop` and PR into it (only `develop`, `release/*`, `hotfix/*` target `main`), but an admin can still merge a red PR."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L36-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `develop` is governed by the ruleset `line` with nobody in the bypass list, maintainer included, and `validate` is required on neither branch; only `main` keeps "Enforce for admins" off (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3–4.3a).

CLAUDE.md L14, L115. `branch-policy.yml:43-57` enforces it; its check `validate` is required on both branches. The name regex (`branch-policy.yml:47`) matches `feature/x` and not `my-branch` [ran].

`enforce_admins` is off on `develop` and `main`. The page proposes no code change, only turning on "do not allow bypass" (Q10).

Check: `.github/workflows/branch-policy.yml` (exists).
