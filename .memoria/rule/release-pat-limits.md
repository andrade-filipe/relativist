---
type: rule
description: "Planned for W6, not built yet: the release-plz PAT must be classic `public_repo`, expire in 90 days, never have `workflow`, `admin:*` or `delete_repo`, and be exposed only to the two release-plz jobs."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L112-L143,L144-L179" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

These limits come from ADR 0002 (2026-12-18, status proposed), which is design only: the build is W6, and on 2026-12-26 the repository has no `release-plz.toml` and no release-plz workflow.

- Owner is to be the machine account (D2). Scope `public_repo` only; fall back to `repo` if S3–S5 show a tag, branch or PR step is refused (as in F8).
- Expiry 90 days, then rotate (GitHub strongly recommends an expiry; infinite lifetimes are otherwise allowed). No `workflow`, `admin:*` or `delete_repo`. The design stores no admin PAT.
- It will only need to push the `release/*` branch and bump commit, open and update the PR, create the tag (expected to be blocked by the `v*` tag ruleset as it stands) and read PRs.
- A token beyond `GITHUB_TOKEN` is required for CI on the release PR and for the tag-triggered build (F8).
- Cost: classic scopes are broader than needed and cannot be limited to one repo (the price of using a collaborator account). Accepted in the design because the account is to have no access beyond repos the maintainer invites it to, no admin role, and the secret is to reach only the release-plz jobs. The maintainer reviews and merges its release PRs, which go into `main`.
