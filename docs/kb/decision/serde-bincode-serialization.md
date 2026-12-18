---
id: decision/serde-bincode-serialization
type: decision
title: serde plus bincode for net serialization
aliases: [SPEC-02/R27]
modules: [relativist-core/src/protocol/bincode_v2.rs, relativist-core/src/net/core.rs]
verified_by: []
depends_on: [contract/net-serialization]
status: current
---

**Context.** Nets cross the network between coordinator and workers. The prototype hand-rolled a TLV `[Int]` format that was
verbose and prone to parse bugs.

**Options.** A custom fixed-width binary layout (memcpy-friendly, size predictable), versus `derive(Serialize, Deserialize)` with bincode.

**Outcome.** serde + bincode, centralized in `protocol/bincode_v2.rs` (standard config: little-endian, varint). Round-trip identity
holds by construction. The old goal of a *fixed size per element* is not met and is dropped: with varint encoding, sizes
depend on values, and `PortRef` has a compact custom wire form. Revisit only if serialization shows up as a bottleneck in
the grid benchmarks.
