---
type: fact
description: "Five release questions remain open with the maintainer: merge method, where the bump lands, tag creation vs ruleset, 0.x bumps, and `publish = false`."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L180-L204" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:12Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. `develop` → `main` under linear history: rebase (per-commit changelog, SHAs differ), squash (one entry per release), or allow merge commits for this PR type? Evidence: S8.
2. Bump lands on `main` (design as written, plus back-sync PR) or on `develop` (release-plz checked out there, bump travels with the next promotion; needs F6 confirmed in S7)?
3. Tag creation vs `v*` ruleset: (a) add the write role as bypass actor, (b) drop only `creation`, (c) the maintainer pushes the tag personally, (d) reopen a GitHub App for release only. S5 records what works. Also: release PAT on the agents' machine account, or a second one only for releases?
4. 0.x features: keep patch-for-feature (Cargo-correct) or set `features_always_increment_minor = true`?
5. `relativist-core` has no `publish = false`: add it to `Cargo.toml` now or leave until C7?

Sources: design `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.0, C4, C5, C7, W6, §12. release-plz docs (accessed 2026-12-18) under https://release-plz.dev/docs/: `config`, `github/quickstart`, `github/token`, `usage/release-pr`, `changelog/format`, `faq`; source https://github.com/release-plz/release-plz (cloned at b4c3522). git-cliff (https://git-cliff.org, used by release-plz as a library) was not read beyond release-plz's description. Repo facts (`git tag -l`, `gh release list`, `gh api repos/andrade-filipe/relativist/rulesets`, branch protection) read 2026-12-18.
