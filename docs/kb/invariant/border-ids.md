---
id: invariant/border-ids
type: invariant
title: Border ids never collide with the net's free ports
aliases: [SPEC-04/R12, SPEC-04/R15, SPEC-04/R15a]
modules: [relativist-core/src/partition/, relativist-core/src/merge/helpers.rs]
verified_by:
  - relativist-core/src/partition/helpers.rs::test_classify_wires_border_id_after_freeport
  - relativist-core/src/partition/helpers.rs::test_classify_wires_no_preexisting_freeport
  - relativist-core/src/partition/helpers.rs::test_classify_wires_border_id_range
  - relativist-core/src/partition/helpers.rs::test_max_freeport_id_excludes_disconnected
  - relativist-core/src/merge/helpers.rs::test_rebuild_excludes_lafont_freeports
  - relativist-core/src/merge/core.rs::test_merge_preserves_lafont_freeports
depends_on: [concept/freeport-and-border]
status: current
---

**Statement.** In `split`, new border ids start at the highest free-port id of the net + 1, or at 0, so they do not reuse an interface id. The scan
covers the port array and `freeport_redirects`, which alone holds free ports linked to each other. Each partition carries the range `[border_id_start, border_id_end)`. After `split`,
`FreePort(id)` is a boundary sentinel **iff** the id is in that range and is not `u32::MAX` (`DISCONNECTED`).

**Why it matters.** The two kinds of free port are one Rust variant. A border id reusing an interface id would make the merge wire
the interface of the input into the interior of the net: the program's inputs and outputs are lost. The range test needs no set and
stays valid after reduction, when the index itself is stale.

**How it is checked.** The tests above. The streaming partitioner cannot scan a net that does not exist yet: it numbers from 0 and skips the
interface ids it has already seen in the stream, so an interface id can fall inside its range. The numbers differ, so no test may compare absolute ids across the two paths.
