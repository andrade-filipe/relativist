---
id: contract/wire-frame
type: contract
title: The wire frame - header, checksum, compression and limits
aliases: [SPEC-06/R6, SPEC-06/R7, SPEC-06/R8, SPEC-06/R9, SPEC-06/R10, SPEC-06/R29, SPEC-06/R34, SPEC-18/R9, SPEC-18/R10, SPEC-18/R12, SPEC-18/R13, SPEC-18/R14, SPEC-18/R15, SPEC-18/R16, SPEC-18/R17, SPEC-18/R18, SPEC-18/R19, SPEC-18/R32, SPEC-18/R38, SPEC-19/R35, SPEC-19/R36]
modules: [relativist-core/src/protocol/frame.rs, relativist-core/src/protocol/compression.rs, relativist-core/src/protocol/bincode_v2.rs]
verified_by:
  - relativist-core/src/protocol/frame.rs::frame_header_size_is_nine
  - relativist-core/src/protocol/frame.rs::test_frame_header_byte_order
  - relativist-core/src/protocol/frame.rs::test_checksum_mismatch
  - relativist-core/src/protocol/frame.rs::checksum_is_on_uncompressed_payload
  - relativist-core/src/protocol/frame.rs::test_payload_too_large
  - relativist-core/src/protocol/frame.rs::frame_v2_unknown_flag_bit_rejected
  - relativist-core/src/protocol/frame.rs::lz4_compresses_above_threshold
  - relativist-core/src/protocol/frame.rs::lz4_skips_below_threshold
  - relativist-core/src/protocol/frame.rs::bytes_sent_per_round_includes_new_header_byte
  - relativist-core/src/protocol/compression.rs::lz4_helper_oversized_declared_size_is_error
depends_on: [decision/wire-v2-encoding]
status: current
---

Every message is `[u32 LE length][u32 LE CRC-32][u8 flags][payload]`: a 9-byte header.

- `length` counts the payload **as sent** (compressed if it is). The checksum is CRC-32 (IEEE polynomial,
  `crc32fast::hash`) of the **uncompressed** payload, so the receiver decompresses first and verifies second. Flags are not
  covered.
- A checksum on top of TCP was kept, against trusting TCP alone: it catches our own send and receive bugs (overflow,
  off-by-one), which TCP does not see, and names them instead of decoding garbage. Its cost was judged negligible
  next to serialization and the network.
- Flags: bit 0 LZ4, bit 1 rkyv archive ([[decision/zero-copy-archive]]), bits 2-7 must be zero. A reserved bit or a
  `length` above the maximum is refused **before** any allocation: the bytes come from the network.
  Refusing unknown bits is also what lets a later format use them: an older receiver stops with `UnknownFlags` instead of misreading
  the new frame in silence.
- Maximum payload: **1 GiB** (`NodeConfig::max_payload_size`). It was 256 MiB; large dense partitions legitimately exceeded
  that. It is a guard against hostile input, not a memory budget.
- A payload of **1024 bytes** or more is LZ4-compressed: a `u32` LE uncompressed size, then the block. The declared size is
  capped at 1 GiB, so a forged prefix cannot force a huge allocation. Small delta messages therefore go raw.
- `--compression-threshold` is accepted, but every send today uses the fixed 1024.
- Byte counts (`bytes_sent_per_round`, `bytes_received_per_round`) include the header and measure what crossed the wire.

```text
09 00 00 00 | <crc> | 00 | 9 payload bytes
```
