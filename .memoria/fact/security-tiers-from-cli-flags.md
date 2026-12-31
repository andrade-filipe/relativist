---
type: fact
description: "The security tier comes purely from --token and TLS flags, never from bind address or environment; TLS without --token is a config error. Tier 3 is refused today: no transport encrypts."
sources: [{ resource: "90037db:docs/operations/security-observability.md#L12-L80" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T18:39:00Z" }
---
`security::detect_tier(has_token, has_tls)` returns `security::SecurityTier`, logged at `INFO` on startup. Specs: SPEC-10 (security), SPEC-11 (observability); code in `relativist-core/src/security/` and `observability/`. Operations doc: `docs/operations/security-observability.md` (there, "default" means always compiled; "feature-gated" means compiled out without `--features <name>`).

What SPEC-10 R1 requires of each tier. Tier 3 cannot be reached yet: the transport has no TLS, so the `--tls-*` flags are refused.

| Tier | Flags | Auth | Encryption | Integrity | Bind | Use |
|---|---|---|---|---|---|---|
| 1 `Development` | none | none | none | CRC32 (wire) | `127.0.0.1:9000` | local testing, single-host Docker Compose |
| 2 `PrivateNetwork` | `--token` | token | none | CRC32 (wire) | explicit `--bind` | LAN, VPN, private cloud |
| 3 `Production` | `--token` + TLS | token | TLS 1.3 | TLS (subsumes CRC32) | explicit `--bind` | untrusted network, cloud |

Tier 1 needs zero configuration: `relativist coordinator --workers 2 --input net.bin`.

TLS flags without `--token` are rejected by `build_security_config`, because TLS alone encrypts but lets any host that trusts the CA register as a worker.
