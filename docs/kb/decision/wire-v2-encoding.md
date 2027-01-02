---
id: decision/wire-v2-encoding
type: decision
title: Varint bincode, compact PortRef and LZ4 on the wire
aliases: [SPEC-06/R11, SPEC-06/R15, SPEC-18/R1, SPEC-18/R2, SPEC-18/R5, SPEC-18/R6, SPEC-18/R7, SPEC-18/R8, SPEC-18/R34]
modules: [relativist-core/src/protocol/bincode_v2.rs, relativist-core/src/protocol/compression.rs, relativist-core/src/net/types.rs]
verified_by:
  - relativist-core/src/net/types.rs::test_portref_compact_disconnected_is_one_byte
  - relativist-core/src/net/types.rs::test_portref_compact_round_trip_t2_set
depends_on: [decision/serde-bincode-serialization]
status: current
---

**Context.** Whole partitions cross the wire every round, so bytes and serialization time are the main per-round cost. The
first format was bincode 1 with fixed-width integers: 9 bytes for a port reference (already about half the size of the
prototype's `[Int]` lists).

**Options.** Codec: bincode 2, or postcard (similar size and speed, but a different crate to move every derive to). Compression:
LZ4 or zstd. Marking compression: a flags byte, a bit stolen from the CRC (weaker integrity), a per-frame magic number, or a
marker inside the payload (the receiver would have to decompress to learn the mode). Checksum over compressed or uncompressed
bytes.

**Outcome.**
- bincode 2, standard config (varint). Fixed width for predictable sizes is dropped.
- `PortRef` writes its own form: tag `0x00` agent port (varint id, port byte), `0x01` free port (varint id), `0xFF` alone for
  `DISCONNECTED`. An agent port with a small id takes 3 bytes. Disconnected slots are very common and would otherwise cost
  6 bytes each.
- **LZ4, not zstd:** on localhost and LAN, throughput matters more than ratio, and `lz4_flex` is pure Rust. Net data is
  repetitive enough to compress well anyway. A WAN with scarce bandwidth is what would reopen this.
- CRC over the uncompressed bytes: a corrupt block that still decompresses is caught.

**Set aside:** an HVM2-style port as one tagged `u32` (no parsing). It changes the in-memory `PortRef` for a gain of about
30% over bincode; it stays the next step if serialization is measured as the bottleneck.

The v1 and v2 formats have no bridge.
