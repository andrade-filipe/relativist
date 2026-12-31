---
type: fact
description: "Default log filter directives must start with `relativist_core::`; with the old `relativist::` prefix they matched nothing and coordinator INFO was silently hidden."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md#L71-L129" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`EnvFilter` targets follow the crate name, not the product or binary name. A directive with the wrong prefix raises no error: it just never matches, and events fall to the trailing `warn` catch-all. The same applies to a hand-written `RUST_LOG`.
