---
type: decision
description: "Agents open PRs under their own identity, never the maintainer's, so review and CODEOWNERS mean something; decided on 2026-12-18 (D2): a machine account, not a GitHub App."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L173-L201" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:31Z" }
---
- Agents open PRs as a machine account, so the maintainer's review is a real review. The design (§7.0, §12) left GitHub App vs machine account open; the decision log `2026-12-17-padrao-profissional-grelha.md` settled it on 2026-12-18 (D2): machine account, because the repository stays on a personal account (D1). The maintainer creates the account.
- Cross-repo automations (`sync-project`, `digest`, `label-sync`) run only in `andrade-filipe/.github`, which holds the one classic PAT as a repo secret. They trigger only on `schedule`/`workflow_dispatch`, never on events from forks.
- Scope: Relativist + the `.github` repo. Label and Project sync start with Relativist only; other repos (and PR-Agent on private ones) wait for W7, once the pilot has numbers.
