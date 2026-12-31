---
type: fact
description: "The test at `partition/streaming.rs:2053` claims the module would not compile with tokio, but tokio is a normal dependency of the crate, so it would; slice S1 replaces it."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`partition/streaming.rs:2053` says the module would not compile if it used tokio. tokio is a normal dependency in `relativist-core/Cargo.toml`, so it would compile. Slice S1 replaces the test (pending as of 2026-12-24).
