---
type: decision
description: "Publishing to crates.io (C7) is undecided, so release-plz runs with publish = false (tags and changelog only) and there is no cargo-semver-checks gate."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L173-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Until C7 is decided: release-plz with `publish = false` (tags + changelog only), and no `cargo-semver-checks` gate.
