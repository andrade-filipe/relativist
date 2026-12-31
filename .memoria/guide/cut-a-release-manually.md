---
type: guide
description: "Release by PR `release/x.y.z` from `develop` into `main`, then tag `main`; tags must be ≥ v0.20.0."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L202-L259" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:38Z" }
---
```bash
git switch develop && git switch -c release/0.23.0
gh pr create --base main --head release/0.23.0 --title "release: v0.23.0" --fill
# after merge:
git switch main && git pull
git tag v0.23.0 && git push origin v0.23.0
gh release create v0.23.0 --generate-notes
```

`0.23.0` is an example; that tag already exists. Version floor: tags ≥ v0.20.0 (v0.20, 0.21, 0.22 exist); never regress to `v0.1x`. `release.yml` builds artifacts on the tag.

ADR 0002 (`docs/adr/0002-release-model.md`) says `release.yml` itself creates the GitHub release, and the `create-release` job in `.github/workflows/release.yml` does so, so check whether the last command is still needed. That ADR, dated 2026-12-18 and with status `proposed` (not yet accepted by the maintainer), designs release-plz to replace the manual tagging (build is W6).
