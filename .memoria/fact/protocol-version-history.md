---
type: fact
description: "PROTOCOL_VERSION is 7 and peers must match; every schema change bumps it, and older frozen .bin files become unreadable (regenerate them)."
sources: [{ resource: "90037db:docs/reference/file-formats.md#L158-L202" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:45Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`PROTOCOL_VERSION` is in `protocol::coordinator` (SPEC-06 handshake). Any `Register.protocol_version` that is not equal to it, lower or higher, gets a `RegisterNack` whose `reason` is free text: `protocol version mismatch: expected X, got Y`. The worker recognizes that phrase and returns `ProtocolError::VersionMismatch`. The typed `ProtocolVersionMismatch { coordinator, worker }` is a `JoinNackReason`, sent in `JoinNack` to a `JoinRequest`. Because the check is for equality, a predecessor also rejects a newer peer at the handshake; nothing is silently reinterpreted there. The docs call this rejection `UnsupportedVersion`, but `ProtocolError` has no variant with that name.

| V | Driver | Change |
|---|---|---|
| 1 | SPEC-06 v1 | bincode v1, frame header v1, no compression |
| 2 | SPEC-18 | wire format v2 |
| 3 | SPEC-18 R28 | amendment to v2 |
| 4 | SPEC-20 | elastic-grid fields (TASK-0417) |
| 5 | SPEC-22 §3.1 R9a | `Net.free_list: Vec<AgentId>` serialized (D-009); v4 nets lack it |
| 6 | SPEC-21 §3.7 R37c | pull dispatch: `RequestWork`, `NoMoreWork` |
| 7 | SPEC-19 §3.4 R35a | `free_list` suffix in `CompactSubnet` (D-011, commit `c4c80b8`); REJECT-v6 policy |

Frozen `.bin` files (e.g. `reproduce_article/results/locked/v1_local_baseline/*.bin`) cannot be read by newer binaries. This is accepted because frozen baselines feed no later code; regenerate with `relativist generate`.
