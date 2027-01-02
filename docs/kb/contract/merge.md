---
id: contract/merge
type: contract
title: merge - recombining reduced partitions
aliases: [SPEC-05/R1, SPEC-05/R3, SPEC-05/R4, SPEC-05/R5, SPEC-05/R6, SPEC-05/R7, SPEC-05/R8, SPEC-05/R9, SPEC-05/R11]
modules: [relativist-core/src/merge/core.rs]
verified_by:
  - relativist-core/src/merge/core.rs::test_merge_single_partition_no_borders
  - relativist-core/src/merge/core.rs::test_merge_border_wire_restored
  - relativist-core/src/merge/core.rs::test_merge_border_auxiliary_no_redex
  - relativist-core/src/merge/core.rs::test_merge_preserves_lafont_freeports
  - relativist-core/src/merge/core.rs::test_merge_root_propagation
  - relativist-core/src/merge/core.rs::test_merge_next_id_is_max
  - relativist-core/src/merge/core.rs::merge_combines_partition_free_lists_correctly
  - relativist-core/src/merge/core.rs::qa_d009_004_merge_deduplicates_free_list_across_partitions
depends_on: [contract/free-port-index, invariant/distributed-id-uniqueness, contract/net-operations]
status: current
---

`merge(plan)` consumes the plan and returns `(net, border_redex_count)`. It does **not** reduce: the caller resolves the borders
([[decision/lenient-and-strict-bsp]]).

Preconditions: every partition is reduced to local normal form, its index rebuilt ([[contract/free-port-index]]), and the id ranges
are disjoint, so agents are copied by id with no remapping.

- Internal wires are copied; non-border free ports are kept; `root` comes from the partition that has it.
- Each border is restored with `Net::connect`, which queues a redex when both ends are principal; those are what the count reports.
- An indexed end that is itself a border (a rule tied two sentinels together) is not an end of the wire. The merge starts at a real
  end and crosses one border after another, always leaving by the partition it did not enter from, however many there are
  (SPEC-05 R5a). A wire with no end is a loop and vanishes. The walk crosses at most as many borders as the plan has.
- A border with fewer than two indexed ends at merge time is skipped: no wire, no count, no error. The old spec blamed erasure, but
  erasure does not remove a sentinel, the new ERA takes it over ([[contract/free-port-index]]). In debug builds an agent port left
  unwired fails the invariant check below.
- `next_id` is the maximum over partitions, so later agents cannot collide with any worker's; the free list is the partitions' free ids whose slot is still empty, without duplicates.
- Partition redex queues are discarded (after `reduce_all` they only hold stale entries). The new queue's order is unspecified, and
  nothing may depend on it.
- Debug builds assert disjoint id ranges, partition queues holding only stale entries, and all net invariants.

gap: no test merges a plan where a border has a missing end.
