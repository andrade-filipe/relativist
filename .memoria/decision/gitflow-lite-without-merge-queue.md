---
type: decision
description: "Partly out of date, open the note: Keep GitFlow-lite enforced by branch-policy.yml with rules on develop and main; no native merge queue (organization repos only), and release automation must fit the model."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L173-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `branch-policy.yml` now only informs and does not block, and `develop` is guarded by `line / check`, `line / guard` and `line / review` (.github/workflows/branch-policy.yml, docs/MAINTAINER-GITHUB-SETUP.md §4.2–4.3).

- `feature/*` → `develop` → `main` via `release/*`, enforced by `branch-policy.yml`.
- Rules (Q10) apply to `develop` and `main`.
- GitHub's native merge queue is out: it exists only for organization repos.
- Release automation must fit: release-plz with `pr_branch_prefix = "release/"`, base `main`; decided in W1, built as a spike first (C4).
