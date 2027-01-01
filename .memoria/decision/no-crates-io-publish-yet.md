---
type: decision
description: "Do not publish to crates.io for now; the question returns in wave W6 (release). `publish = false` is set in `relativist-cli` and `xtask`, but not in the library crate `relativist-core`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md#L8-L38" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:20:23Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

crates.io publication deferred.

Maintainer decision B2, 2026-12-18. Publishing is irreversible.

The decision says `publish = false` stays. In the code, only `relativist-cli/Cargo.toml` and `xtask/Cargo.toml` have it. `relativist-core/Cargo.toml` has no `publish` key, so the library crate is not protected by `publish = false`: only the decision holds it back. `docs/adr/0002-release-model.md` says so and leaves as an open question whether to add the key now or wait for the crates.io decision (slice C7).
