---
type: decision
description: "rkyv zero-copy (SPEC-18) is opt-in, not default (R20), because it only pays off when deserialize cost dominates; `--use-zero-copy` is not wired to the send path yet."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L38-L51" }, { resource: "90037db:docs/roadmap.md#L126-L163" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:17Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Zero-copy stays opt-in.

Gate by design: `--features zero-copy` at build time (both peers) plus `--use-zero-copy` at runtime (default `false`, no effect without the feature). Reserved for measurement on Phase 3 LAN axis 2 (roadmap 2.24, marked done as opt-in).

In place now: the archive path exists in `src/protocol/frame.rs` (`send_frame_v2`, and decoding in `recv_frame`), but only tests call `send_frame_v2`. The coordinator and worker send only through `send_frame`, and nothing reads `transport.use_zero_copy` to choose the path, so `--use-zero-copy` has no effect even when built with the feature. A measurement made with the flag today measures the bincode path.

The design covers the hot-path messages `AssignPartition` and `PartitionResult`: fields are read straight from the received, LZ4-decompressed buffer, with no deserialize pass or allocation. A frame-header flag bit marks bincode (0) or rkyv (1), so the sender chooses and the receiver adapts.

**Meant for when** partitions are large (>1 MB) and deserialize is a hotspot, the network is fast (10 GbE, loopback) so receiver CPU is the bottleneck, or LAN timings must be free of deserialize variance.

**Costs:**
- Slightly larger on the wire (offsets/metadata), largely closed by LZ4.
- Touched types carry both serde and rkyv derives; schema changes must keep both consistent.
- Needs 16-byte buffer alignment (`AlignedVec`, `src/protocol/frame.rs`).

The guide says there is no silent downgrade because a peer without the feature fails the handshake early. The code has no such check: registration compares the protocol version and the token, and `WorkerCapabilities` is empty. Upgrading a live mesh needs a rolling restart with new binaries.
