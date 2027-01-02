---
id: concept/security-tiers
type: concept
title: Three security tiers, chosen by flags
aliases: [SPEC-10/R1, SPEC-10/R2, SPEC-10/R3, SPEC-10/R4, SPEC-10/R5, SPEC-10/R6, SPEC-10/R7, SPEC-10/R8, SPEC-10/R20, SPEC-10/R21, SPEC-10/R22, SPEC-10/R24, SPEC-10/R25, SPEC-10/R26, SPEC-10/R28, SPEC-10/R28a, SPEC-10/R29, SPEC-10/R30, SPEC-10/R32, SPEC-10/T5, SPEC-10/T6, SPEC-10/T8, SPEC-10/T9]
modules: [relativist-core/src/security/]
verified_by:
  - relativist-core/src/security/mod.rs::test_detect_tier_development
  - relativist-core/src/security/mod.rs::test_detect_tier_private_network
  - relativist-core/src/security/mod.rs::test_build_security_config_tls_without_token_rejected
  - relativist-core/src/security/mod.rs::test_build_security_config_tls_with_token_refused_until_transport_has_tls
  - relativist-core/src/protocol/frame.rs::test_payload_too_large
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_drops_a_silent_connection
  - relativist-core/src/config.rs::test_parse_coordinator_minimal
depends_on: [decision/token-auth-without-mtls]
status: current
---

**Today only two tiers can run.** TLS is not implemented in any transport: the `--tls-*` flags (feature `tls`) are refused, and the
certificate loaders exist without a handshake. On an untrusted network use a VPN or an SSH tunnel.

| Tier | Selected by | Meaning |
|---|---|---|
| 1 Development | no `--token` | no auth, no encryption; meant for localhost, works with zero configuration |
| 2 Private network | `--token` | workers must present the token; traffic in clear; CRC32 only catches accidents |
| 3 Production | token and TLS flags | refused today; design: server-only TLS 1.3 under the framing |

The tier comes **only** from flags, never guessed from the bind address, so the operator can predict it. TLS without a token is
rejected in the design too: encryption alone lets any host that trusts the CA register. Binding `0.0.0.0` warns, and warns again
without a token, but proceeds. Localhost is the default bind so that exposure is a deliberate act.

Also by design: an oversized frame is refused from its header, before allocating or reading it ([[contract/run-lifecycle]] for the
limit), and a new connection has 30 s to send its `Register`.
