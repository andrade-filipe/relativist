---
type: fact
description: "Partly out of date, open the note: release-plz's single-trunk design costs a back-sync PR per release, and linear history forces squash or rebase from `develop` to `main`."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L144-L179" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The Conventional-Commit title rule is no longer enforced, since `branch-policy` only informs and is not a required check (.github/workflows/branch-policy.yml, docs/MAINTAINER-GITHUB-SETUP.md §4.3).

- Good: version, changelog and tag come from one reviewed PR, sourced from the already enforced Conventional Commits. `release.yml` stays until dist replaces it (C5); the first release-plz tag still triggers it.
- Good: nothing changes in the shipped crates' `Cargo.toml`; no crates.io decision is forced.
- Cost: with a `main`-only PR the bump commit is not on `develop`. Each release needs a back-sync PR (head `chore/...` or `release/...`, since `branch-policy` rejects `main` as head), unless S7 shows `develop` works as base.
- Risk: `main` requires linear history, so no merge commits. Squash collapses a release into one changelog entry; rebase keeps entries but rewrites SHAs. The last `develop` → `main` PR, #28 (2026-06-26), was a merge commit; how it passes today is not verified.
- Risk: the `v*` ruleset bypasses only the admin role; until the maintainer picks a fix, W6 cannot be fully automatic.
- Risk: release-plz's default for a 0.x `feat:` is a patch bump, which may surprise changelog readers.
