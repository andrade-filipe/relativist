---
type: fact
description: "As of 2026-12-18 version bump, changelog and tag were manual, and tags v0.20.0 to v0.22.0 point at a `Cargo.toml` still saying `0.20.0-pre`."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L9-L53" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `release.yml` runs on a pushed `v*` tag: Linux and Windows binaries plus `.deb`, notes from `git log`, GitHub release. Nothing bumps versions, writes the changelog or creates the tag.
- `CHANGELOG.md` has one section per tag since `v0.10.1`; the missing `v0.11.0` and `v0.20.0`–`v0.23.0` sections were written by hand in #70.
- `v0.20.0`..`v0.22.0` commits say `0.20.0-pre` in `Cargo.toml`; `v0.23.0` says `0.23.0`. `gh release list` shows no GitHub release for `v0.22.0`.
- Two shipped crates share `version.workspace = true`: `relativist-cli` has `publish = false`, `relativist-core` has no `publish` key. The workspace's `xtask` is a never-released dev tool; spike S1 must exclude it from release-plz config.
- `main` requires linear history and `Check, Lint, Test, Build` and `validate`; a `v*` tag ruleset (create, delete, update, force push) is bypassed only by the admin role.
