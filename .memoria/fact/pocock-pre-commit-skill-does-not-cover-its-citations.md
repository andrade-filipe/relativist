---
type: fact
description: "Partly out of date, open the note: The `pocock-setup-pre-commit` skill is Node-only (Husky, Prettier) and has no branch-name warning, secret-scan hook or `.gitignore` template, although repo docs and audit agents cite it for those."
sources: [{ resource: "90037db:.claude/skills/pocock-setup-pre-commit/SKILL.md#L1-L10,L11-L112" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The local hook is now `.githooks/pre-commit`, which checks formatting; docs/MAINTAINER-GITHUB-SETUP.md §4.5 no longer cites the skill, and the audit agents that cited it are gone from `.claude/`.

The skill requires `package.json` and does not apply to Rust, Python or Go repositories; it points those to pre-commit.com or lefthook. Relativist's local hook is `.githooks/pre-push`.

Citations that its text does not back:
- `docs/MAINTAINER-GITHUB-SETUP.md` §4.5 points to it for a client-side warning on bad branch names. It has none.
- The readiness-remediator agent asks for its "baseline template" for `.gitignore` (build output, `.env`, OS files, IDE files). It has none.
- The secrets-git-reviewer agent uses it as the reference for pre-commit secret-scan hooks and the `.gitignore` baseline. It has neither.

For secret scanning, the remediator itself names `.pre-commit-config.yaml` with `detect-secrets` or `gitleaks`, then `pre-commit install`.
