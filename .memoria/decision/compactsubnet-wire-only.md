---
type: decision
description: "TCP sends partitions as CompactSubnet (live data only), adopted because dense subnets exceeded the old 256 MiB frame cap (now 1 GiB); disk .bin and memory keep the dense Net."
sources: [{ resource: "90037db:docs/reference/file-formats.md#L76-L157" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:22Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:45Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Why: under `ContiguousIdStrategy` the last worker's subnet spans the whole `max_id + 1` range even with few live agents, so dense `Vec<Option<Agent>>` / `Vec<PortRef>` would exceed the protocol frame cap, which was 256 MiB at the time.

The cap is now 1 GiB (`DEFAULT_MAX_PAYLOAD_SIZE = 1_073_741_824`, `relativist-core/src/protocol/frame.rs:45`). It was raised from 256 MiB as part of the same L6 fix, because large nets in which every agent slot is live exceed 256 MiB even with `CompactSubnet`.

`relativist-core/src/partition/compact.rs` serializes only live agents and non-`DISCONNECTED` ports plus arena sizes, via serde `serialize_with`/`deserialize_with` on `Partition::subnet`.

Invariant: `Net -> CompactSubnet -> Net` preserves `agents`, `ports`, `redex_queue`, `next_id`, `root` byte for byte. `free_list` (recycled-id ledger, SPEC-22) is carried verbatim and checked on inflate (`validate_free_list`). Omitting it made `next_id` diverge between coordinator and worker (QA-D009-001), fixed by the v7 suffix.
