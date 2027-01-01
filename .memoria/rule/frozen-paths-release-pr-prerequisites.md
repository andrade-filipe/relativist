---
type: rule
description: "Partly out of date, open the note: Before the frozen-paths step lands, the maintainer must confirm releases go `develop` → `main` directly (a `release/x.y.z` PR would be red) and draft PR #52 must be merged or its files moved."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L242-L267" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `validate` is no longer a required check on `develop` or `main`, so a red frozen-paths step there would not block the release PR (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3 and §4.3a).

**Why it skips the release PR:** `branch-policy.yml` also runs on `develop` → `main`, and that PR carries the three files under `docs/_archive/github-templates/` added by #49, so the required check `validate` would block the release. The skip requires all three of base, head and head repository, because a fork can also name its branch `develop`.

Before it lands:
1. **The maintainer confirms the release path.** `docs/MAINTAINER-GITHUB-SETUP.md` §9 still says to cut `release/x.y.z` from `develop` into `main`. Such a PR is still checked and would be red, even after `develop` is merged into `main`: `main` requires linear history, so that merge is a squash or rebase and the next PR still lists those files. ADR 0002 has releases go `develop` → `main` directly. If confirmed, §4.1 and §9 of that page are corrected first. A branch cut from `main` that goes back into `develop` has the same problem.
2. PR #52 (an open draft on 2026-12-24) adds two files under `docs/_archive/backlog/`. Merge it first, or move them.

Check: the skip branch of the `Frozen paths` step in `branch-policy.yml` (still to be written); proof is the release PR printing `skipped`.
