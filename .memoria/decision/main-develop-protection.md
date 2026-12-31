---
type: decision
description: "Partly out of date, open the note: Protection applied to `main` and `develop` on 2026-06-26 (1 approval, strict checks, linear history, enforce-admins OFF so only the admin self-merges); since 2026-12 `develop` merges once required checks and an automatic review pass, while `main` still waits for the owner."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L83-L146,L260-L281" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `develop` now has the ruleset `line` (0 approvals, three `line /` checks, code-owner review on the paths listed in `.github/CODEOWNERS`, which is no longer `* @andrade-filipe`, and an empty bypass list) with classic protection off, and `main` keeps one approval without the old required checks (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3, §4.3a).

For `develop`, the rule that only the maintainer merges was in force until 2026-12; now GitHub merges once the required checks and an automatic review pass. `main` still waits for the owner.

Applied 2026-06-26, identical on both at that date (Settings → Branches, or Rules → Rulesets):
- PR required, no direct pushes; **1 approval**. GitHub forbids approving your own PR, so no collaborator can merge their own.
- Dismiss stale approvals; `require_last_push_approval` (a post-approval commit reopens review).
- Required checks, branches up to date (`strict`): **`Check, Lint, Test, Build`** (the `ci` job) and **`validate`** (`branch-policy`). Do not require `extended-tests`.
- Conversation resolution; linear history (matches the fast-forward style); no force push; no deletion.

**Code-owner review NOT required:** `.github/CODEOWNERS` is `* @andrade-filipe` only, so it would deadlock the maintainer's own PRs. Revisit after adding co-owners (e.g. `yurifarod`).

**Enforce for admins OFF, on purpose:** the single admin can merge their own PRs; push collaborators `yurifarod`, `Rodriggo-Marcelino` and fork PRs are bound by the approval rule. Policy as set on 2026-06-26: *"nobody but me accepts their own PR."* Turn it on only if a second admin exists and nobody should self-merge.

As applied on 2026-06-26 (classic protection API):

```bash
for BR in main develop; do
  gh api -X PUT "repos/andrade-filipe/relativist/branches/$BR/protection" --input - <<'JSON'
{
  "required_status_checks": { "strict": true, "contexts": ["Check, Lint, Test, Build", "validate"] },
  "enforce_admins": false,
  "required_pull_request_reviews": {
    "dismiss_stale_reviews": true,
    "require_code_owner_reviews": false,
    "required_approving_review_count": 1,
    "require_last_push_approval": true
  },
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false,
  "required_conversation_resolution": true
}
JSON
done
```
