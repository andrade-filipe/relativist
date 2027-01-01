---
type: fact
description: "release-plz needs `git_only` to read versions from tags, manages only PRs with its branch prefix, and targets the checked-out branch in source although the docs say the default branch."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L79-L93,L94-L111" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Docs base: https://release-plz.dev/docs/

- `pr_branch_prefix` (default `release-plz-`): only matching PRs are managed; branch = prefix + timestamp (`release-plz-2024-04-03T21-57-37Z`). Close the old PR before changing it. (`config`, `usage/release-pr`)
- `publish = false`: no `cargo publish`, tags still created, registry still queried for the latest release. `git_only = true` reads git tags (none = initial release) and tags `publish = false` packages; `git_only` with `publish = true` is an error. (`config`)
- Defaults: `git_release_enable` true, `git_tag_enable` true, `git_tag_name` `{{ package }}-v{{ version }}` for several public packages, `v{{ version }}` for one. (`config`)
- `release_always` defaults to true (release on every run); false releases only on release-PR merge (GitHub only). The docs prose names `release-plz-`, but `command/release.rs` matches the configured prefix; spike S5 checks that merging `release/<ts>` releases.
- Changelog: git-cliff as a library, Keep a Changelog by default, customised via `[changelog]`. Conventional Commits: `fix:` patch, `feat:` minor, `!` major; non-conforming gives patch under `### Other`. (`changelog/format`, `faq`)
- 0.x: how breaking changes bump is **not verified**. Docs offer `features_always_increment_minor` and say `0.x.y` → `0.x.(y+1)` is the Cargo-correct feature bump, so by default `feat:` is a patch here.
- PR base: docs say `base_branch` is the repo default branch; source uses the branch checked out at start (`original_branch`, `git_cmd/src/lib.rs`, `release_pr/mod.rs`). A non-default base is **not verified**; docs never mention GitFlow or `develop`. (repo: https://github.com/release-plz/release-plz)
- CI needs: `release` job `contents: write` + `pull-requests: read`; `release-pr` job `contents: write` + `pull-requests: write`; repo setting "Allow GitHub Actions to create and approve pull requests" on; `fetch-depth: 0`; trigger push to `main`. (`github/quickstart`)
- Changelog header is parsed from `# Changelog` to `## [Unreleased]` (or first `##`), which the current file matches (`crates/release_plz_core/src/changelog_parser.rs`). Handling of a populated `[Unreleased]` body is **not verified**.
- `release` checks out the release PR's latest commit when the merge strategy keeps it (merge, rebase); with squash it releases the latest `main` commit (`website/docs/usage/release.md`).
