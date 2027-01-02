---
id: decision/zero-copy-archive
type: decision
title: rkyv zero-copy for partitions is opt-in, and not wired
aliases: [SPEC-18/R20, SPEC-18/R21, SPEC-18/R22, SPEC-18/R23, SPEC-18/R24, SPEC-18/R25, SPEC-18/R26, SPEC-18/R27, SPEC-18/R36, SPEC-18/R37]
modules: [relativist-core/src/protocol/frame.rs, relativist-core/src/protocol/config.rs]
verified_by: []
depends_on: [contract/wire-frame]
status: current
---

**State.** The archive encoder and decoder exist behind the `zero-copy` cargo feature and are tested. **No run uses them:**
coordinator and worker always send bincode, even with `--use-zero-copy`.

**Context.** For very large partitions (above about 100 MB) decoding may be a visible share of a round.

**Options.** bincode only; rkyv for everything; rkyv only for `AssignPartition` and `PartitionResult`.

**Outcome.** The third, and off by default: rkyv brings alignment rules (16-byte receive buffer), stricter derives and an
opaque format, and its padding is not worth it on small control messages. Received archives are always validated
(`rkyv::access`, never the unchecked form): the peer is untrusted.

How the receiver tells the two archive types apart: `docs/adr/0005-archived-frames-try-both-types.md`. Send-side errors:
`docs/adr/0006-archive-serialize-errors-share-a-variant.md`.
