---
type: decision
description: "Partly out of date, open the note: Adopt release-plz on `main` for version, changelog and tags only (`git_only`, `release/` PR prefix, `release.yml` still publishes); design only, to be built in W6."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L9-L53,L54-L78" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Conventional Commit PR titles are no longer enforced by `branch-policy`, which only informs and is not a required check (`.github/workflows/branch-policy.yml`, `docs/MAINTAINER-GITHUB-SETUP.md` §4.2).

Design source: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, slice C4 and §7.0: automation must fit GitFlow-lite; decided in W1, built in W6.

**Fixed by the maintainer, not reopened:** crates.io publishing is not decided (returns in W6, slice C7); account stays personal (no organization, no merge queue); GitFlow-lite stays; the agent identity is a **machine account** (D2, 2026-12-18), which owns the release token; the maintainer reviews and merges without admin bypass.

**Drivers:** adopt mature open source, write no release tooling; a release PR must be legal into `main` and run CI like any other; no crates.io dependence until C7; least privilege and pinned Actions; keep `release.yml` working until C5 (dist).

**Rejected:**
- git-cliff alone: release-plz already embeds it, and alone it needs our own bump and tag scripts.
- Manual tagging plus changelog backfill: that is the current gap.
- Tag-driven with no PR (a release-plz mode or script committing to `main`): bypasses review and required checks.

Chosen: release-plz (`release-plz/release-plz`, Apache-2.0, default branch `main`, last push 2026-12-14). It opens a release PR (version bump and changelog), then tags on merge. It fits because Conventional Commits are already enforced on PR titles by `branch-policy`. `release-plz.toml`:

```toml
[workspace]
git_only = true                  # versions from git tags; nothing is on a registry
git_tag_name = "v{{ version }}"  # keeps the v0.23.0 tag style and the release.yml trigger
git_release_enable = false       # release.yml still creates the GitHub release until C5
pr_branch_prefix = "release/"    # legal head for a PR into main (branch-policy rule 2)
pr_labels = ["release"]
release_always = false           # release only when the release PR is merged
semver_check = false             # no cargo-semver-checks gate until C7
```

`publish = false` stays in `Cargo.toml`. This refines C4: `publish = false` in `release-plz.toml` still queries the cargo registry; `git_only` is the documented way to read versions from tags.

One version and one tag: one `[[package]]` carries the root `CHANGELOG.md` (`changelog_include = ["relativist-core"]`); the other has tag, release and changelog disabled. Whether this works with `version.workspace = true` is a spike question.

Flow: feature PRs squash into `develop` → `develop` → `main` PR → the push to `main` opens a `release/<timestamp>` PR into `main` → maintainer merges → release-plz tags `vX.Y.Z` → `release.yml` builds and publishes → bump commit synced back to `develop` (open question 2).
