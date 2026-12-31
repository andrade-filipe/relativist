---
type: rule
description: "In protocol code check lengths and limits before allocating, give every wait a timeout, and treat any frame or serialized-type change as a wire-format change needing a version or written decision."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Path: `relativist-core/src/protocol/**`. Bytes come from the network.

- Check lengths and limits **before** allocating.
- Every wait has a timeout.
- A change to a frame or serialized type changes the wire format: it needs a version or a written decision.
