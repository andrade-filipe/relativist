---
type: decision
description: "Per-frame payload chunking is archived: CompactSubnet and raising the cap to 1 GiB removed the problem, and chunking would only add wire complexity."
sources: [{ resource: "90037db:docs/roadmap.md#L92-L125" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

It would have broken large payloads into frames. It was superseded by CompactSubnet (2.20) and the raise of the cap to 1 GiB. At the TCC's scale those problems no longer exist.

Compact subnet encoding (2.20, DONE after v0.9.0, amended in D-009 and D-011): `CompactSubnet` (`relativist-core/src/partition/compact.rs`) separates the wire format (list linear in live agents) from the dense in-memory layout (O(1) reduction loop). It resolved L6 for every config in the TCC matrix. SPEC-19 R35a (D-011 Phase A) added `free_list` to the wire encoding (closes QA-D009-001).
