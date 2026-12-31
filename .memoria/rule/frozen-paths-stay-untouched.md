---
type: rule
description: "Partly out of date, open the note: Never modify `v1-feature-complete`, `docs/_archive/` or `reproduce_article/`, and never commit `docs/rpi/`; only the branch and `docs/rpi/` are really enforced."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L36-L56,L57-L73" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `docs/rpi/` is no longer in `.gitignore` or a rule, `branch-policy.yml` only informs about PRs into `v1-feature-complete`, and the never-edit list is now in `AGENTS.md` under "Never".

State of 2026-12-24/25; **[ran]** means the command was run and gave that result.

- **`v1-feature-complete`** (CLAUDE.md L12): GitHub branch lock, admins included; `branch-policy.yml:59-62` rejects PRs into it; a tag ruleset protects `v*`. `gh api repos/andrade-filipe/relativist/branches/v1-feature-complete/protection --jq .lock_branch.enabled` → `true` [ran].
- **`docs/_archive/`** read-only (L88-90, L111): nothing checks it; PR #49 added 3 files after the freeze. Planned F1 (required): its filter gives 3 paths on PR #49, none on PR #45 [ran]. Slice M8 removes the folder, so that PR must edit F1's list in plain sight.
- **`reproduce_article/`** (L17, L110): nothing in CI. Three `checksums.sha256` files exist and no job runs them. Planned F1 for `results/`, required plus a harness hook. The current checksums cannot be the check: one of the three does not match (contradiction 11 in the source page).
- **`docs/rpi/`** disposable (L85): `.gitignore:73`; `git check-ignore -v docs/rpi/PLAN.md` → `.gitignore:73:/docs/rpi/` [ran]. `git add -f` still works; low risk.

Check: branch lock and `.gitignore` exist; the CI step (F1) failing PRs that touch `docs/_archive` or `reproduce_article/results` is still to be written.
