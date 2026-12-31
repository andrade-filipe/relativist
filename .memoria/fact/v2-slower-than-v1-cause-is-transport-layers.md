---
type: fact
description: "v2's TCP slowdown vs v1 sits in the transport/merge/coordinator layers (SPEC-17/18), not core reduction; the delta and streaming causes the analysis also named are not in the TCP loop. The network timer dominates localhost rounds but also counts serialization and waiting."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L127-L140" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:10:55Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

RF-01: why v2 is slower than v1 on TCP.

The gap is concentrated in TCP slots (sequential is 0.86–1.24×), so it lives in transport, merge and coordinator. Deltas the analysis named between v1 (`8529dd5`) and v2-post (`b079cdc`), checked against the code:

1. SPEC-17 `Transport` trait plus framed reader/writer, where v1 spoke straight to the TCP socket: at least one virtual call per message and an internal buffer copy.
2. SPEC-18 wire format v2: `CompactSubnet` payloads carry framing, version and checksum overhead. Serialization cost per round rose while bytes fell. The analysis also blamed the SPEC-19 delta protocol and a `LocalDeltaDispatch` message, but `LocalDeltaDispatch` is an in-process test driver (`relativist-core/src/merge/grid_delta_integration_tests.rs:58`), not a wire message, and the TCP loop `run_coordinator` exchanges whole partitions (`AssignPartition` / `PartitionResult`), not border deltas.
3. SPEC-21 streaming partition: the analysis said that, even when disabled, `GridConfig.streaming_*` fields and the pull-coordinator FSM sit in the hot path (state checks, mode disjunction R37b), a fixed cost that matters on small workloads. The code does not support this for TCP: `relativist-core/src/protocol/coordinator.rs` references neither.

v2 trades wire bytes for CPU per round. On localhost bytes are nearly free and CPU is real, so it loses; it should win on a real WAN, the Phase 3 scenario the TCC defers. This is the c_o / c_r tradeoff of `docs/roadmap.md` §2.40, and ARG-006 / ARG-007 need it measured on real LAN/WAN.

The same analysis also says the wire is the bottleneck on localhost (TL;DR point 4 and RF-04): network is 0.392 s of a 0.460 s round for ep_500k w=1. That timer does not isolate bytes in transit: it wraps `send_frame` and `recv_frame`, so it includes serialization, compression, the wait while the worker computes, and a peek of up to 50 ms after each worker's result (`relativist-core/src/protocol/coordinator.rs:929-937`, `:1009-1056`). It therefore does not contradict a CPU cost in the transport layers, and does not measure one either.

Verdict: explainable, and the right finding for the TCC. This baseline is the lower bound for the wire-saving win, not the win.
