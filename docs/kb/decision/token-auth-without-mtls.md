---
id: decision/token-auth-without-mtls
type: decision
title: A per-session shared token, not PKI
aliases: [SPEC-10/R23, SPEC-10/R27, SPEC-10/R37]
modules: [relativist-core/src/security/]
verified_by: []
depends_on: []
status: current
---

**Context.** Short research jobs, identical workers, one operator who controls every machine. Development must need no setup.

**Options and outcome.**
- **Tiers instead of always-on security:** mandatory TLS would tax every local run.
- **Shared token** rather than signed identity tokens (HTCondor style) or OAuth: no capabilities, expiry or revocation are needed.
- **Server-only TLS** (designed) rather than mutual TLS: the worker checks it reaches the real coordinator and the token checks the
  worker; client certificates would mean distributing keys (reconsider for several tenants or organizations). Self-signed certificates
  must work. The library is `rustls` (pure Rust, no C dependency), TLS 1.3 only, below the framing so the protocol does not change.
- **No HMAC middle tier:** on a trusted network tampering is out of scope, on an untrusted one TLS covers integrity, and it would add a crypto
  dependency to every build.
- Excluded from the first version: Byzantine fault tolerance (redundant computation), certificate and token rotation, access lists,
  encryption at rest, zeroizing memory.
