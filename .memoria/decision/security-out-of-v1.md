---
type: decision
description: "SPEC-10 R37 keeps mTLS, token rotation, HMAC, ACLs and more out of v1; connection limit and idle timeout are not full DoS protection."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L81-L159" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Excluded by SPEC-10 R37: mTLS, token rotation/expiry, Byzantine fault tolerance, certificate rotation, ACLs, encryption at rest, HMAC message integrity, the `zeroize` crate.

`SecurityConfig` has `max_connections` (default 1024) and an idle timeout (default 30 s), but they are operational defaults, not full DoS protection.
