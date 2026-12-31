---
type: decision
description: "Chosen for release-plz, to be built and tested in W6: a classic PAT of the machine account with `public_repo`, because `GITHUB_TOKEN` triggers no workflows and fine-grained tokens cannot serve a mere collaborator."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L79-L93" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Chosen under D2, in ADR 0002 (2026-12-18, status proposed). It is design only: the build is W6, and on 2026-12-26 the repository has no `release-plz.toml` and no release-plz workflow.

- PRs and tags created with `GITHUB_TOKEN` trigger no other workflows: no CI on the release PR and no `on: push: tags`. Fixes: a PAT (fine-grained: Contents and Pull requests read+write on the one repo) or a GitHub App. The PAT owner authors the PR; release-plz docs suggest a machine user.
- Chosen: **classic PAT of the machine account, scope `public_repo`** (public repo).
- Fine-grained is impossible here: GitHub limits each to resources of a single user or organization and lists contributing to repos where you are an outside or repository collaborator as unsupported; under the design the machine account is only a collaborator.
- **Not verified** that `public_repo` suffices for branch, PR and tag operations (the docs page names no such scope). Spike S2, in W6, tests it, with `repo` as fallback.
- A GitHub App remains an alternative the maintainer could reopen; it would author release PRs instead of the machine account.

Sources (2026-12-18): https://release-plz.dev/docs/github/token ; https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens
