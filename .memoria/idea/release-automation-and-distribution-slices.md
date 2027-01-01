---
type: idea
description: "Staged path: release-plz spike, then cargo-dist binaries, then provenance and SBOM; crates.io publication is irreversible and left to the maintainer."
serve_quando: ["I need to automate releases, ship binaries for several platforms with verifiable build provenance and an SBOM, or decide whether to publish the crate."]
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L298-L310" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **C4** (approval; decided in W1, built in W6): `release-plz` spike with `pr_branch_prefix = "release/"`, base `main`, `publish = false` until C7; backfill the missing v0.20.0–v0.23.0 CHANGELOG entries. `release.yml` (tag `v*`, Linux and Windows builds) stays until C5 replaces it. Done: on a fork or sandbox, a merge produces a `release/*` PR that passes `branch-policy`.
- **C5** (approval): `dist` (cargo-dist) replaces `release.yml`: Linux x86_64/aarch64, macOS, Windows; installers; `cargo binstall` support. Done: a tag produces the release assets.
- **C6** (agent): provenance and SBOM on the existing `release.yml`/`docker.yml`: `actions/attest-build-provenance` (the SLSA generator was archived on 2026-12-02), `cargo cyclonedx`; GHCR image runs as non-root. Done: `gh attestation verify` passes for a release asset.
- **C7** (human): crates.io publication. Irreversible: names and versions are permanent. Done: `cargo publish --dry-run` green; the real publish waits for the maintainer.
