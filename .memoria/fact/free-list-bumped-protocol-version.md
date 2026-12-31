---
type: fact
description: "The free-list moved PROTOCOL_VERSION from 2 to 3, so old binaries cannot read nets with a non-empty free-list and v3+ cannot read frozen v1 .bin baselines."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L87-L104" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:25Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Adopting the free-list (SPEC-22) bumped `PROTOCOL_VERSION` from 2 to 3:

- Pre-SPEC-22 binaries cannot read nets with a non-empty free-list.
- Frozen v1 `.bin` baselines are unreadable to v3+. Regenerate with `relativist generate` if needed.
