---
type: fact
description: "v1 is plain TCP, adequate for LAN and broken on the internet; WAN hardening (SPEC-24) is a draft and a prerequisite for any open-internet claim."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L59-L88" }, { resource: "90037db:docs/roadmap.md#L92-L125" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

v1 limits: no reconnect, no strong per-session auth, no time-sync requirement, no tolerance for transient packet loss.

SPEC-24 (not implemented): session-tracked reconnect on TCP drop, mandatory TLS with strong auth replacing the 3-tier token, explicit RTT/jitter measurement with adaptive batch sizing, WireGuard / Tailscale integration (§2.37). Depends on SPEC-17 (transport abstraction, done) and SPEC-10 hardening.

The threat model and control list (2.21.1) are a draft inside SPEC-24, load-bearing for any "Relativist on the open internet" claim and out of TCC scope.
