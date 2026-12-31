---
type: rule
description: "Partly out of date, open the note: No secret may be in the tracked tree, any blob in the history of any branch to be public, or issue/PR text; a credential deleted from HEAD but still in history is CRITICAL."
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/secrets-git-reviewer.md#L1-L29,L30-L59" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `generation/skills/...` checklists it says to apply are not in this tree, where secrets on a pull request are checked by `line / guard` (CONTRIBUTING.md) alongside GitHub secret scanning and push protection (docs/MAINTAINER-GITHUB-SETUP.md).

- **Patterns:** API keys, tokens, passwords, private keys, connection strings, AWS/GCP/Azure credentials, OAuth secrets. Any hit is CRITICAL.
- **History:** scan every historical blob (equivalent to `git log --all -- . | git show`, or a truffleHog-style scan) on all branches that will be public, not only the default one.
- **Issues and PRs:** if API access is available, scan issue bodies and PR descriptions too.
- **Tracked files:** no `.env`, `.env.local`, `.env.production`, `*.pem`, `*.p12`, `*.pfx` or `*_credentials*`.
- **`.gitignore`:** must exclude build output, local config, `.env` / `.env.*`, `.vscode/`, `.idea/`, `Thumbs.db`, `.DS_Store`.
- **Prevention:** a hook config (`.pre-commit-config.yaml` or equivalent) with a secret scanner (`detect-secrets`, `gitleaks`, `truffleHog`).

Reference checklists to apply: the skill `generation/skills/pocock-git-guardrails/SKILL.md` for history safety and branch protection patterns, and `generation/skills/pocock-setup-pre-commit/SKILL.md` for the pre-commit hook and `.gitignore` baseline.

Source: the Dimension 3 (Secrets & Git Hygiene) reviewer of the Open-Source Readiness Pack (MIT, Context Engineering Framework; `research/concepts/open-source-readiness.md`, §Dim 3). The history scan is backed by REF-0202 `sensitive-material-pre-launch-audit`. The ignore and hook checks rest only on those two skills, with no REF-0201/REF-0202 citation.
