---
type: rule
description: "Security code must compare tokens in constant time, never log them, and never fall back to a plain connection when TLS fails."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Path: `relativist-core/src/security/**`.

- Tokens are compared in constant time.
- Tokens are never logged.
- A TLS failure never falls back to a plain connection.
