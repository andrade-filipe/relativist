---
type: decision
description: "Phase 3 (LAN) does not measure absolute throughput, adverse networks or the L2 fix; LAN is the distributed best case, and strict mode only serves to isolate the RTT signal."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L53-L117" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Not absolute throughput.** Phase 1 already showed high algorithmic overhead in the BSP cycle (limitation L1, `limitations.md`); Phase 3 does not try to hide it.
- **Not adverse-network testing.** No packet-loss injection, WAN or deliberate NIC contention. LAN is the best distributed case.
- **Not a test of the L2 fix.** Phase 1 strict validates L2; Phase 3 only uses strict mode to extract a clean RTT signal.
