---
id: invariant/recycled-id-safety
type: invariant
title: A recycled id never changes what another party holds
aliases: [SPEC-21/R37b, SPEC-22/R6, SPEC-22/R7, SPEC-22/R9, SPEC-22/R10, SPEC-22/R10a, SPEC-22/R10b, SPEC-22/R10c, SPEC-22/R12, SPEC-22/R27, SPEC-22/R27a]
modules: [relativist-core/src/net/core.rs, relativist-core/src/partition/helpers.rs, relativist-core/src/partition/compact.rs, relativist-core/src/merge/core.rs]
verified_by:
  - relativist-core/src/net/core.rs::r10c_protected_tombstone_on_remove_agent
  - relativist-core/src/net/core.rs::validate_free_list_rejects_some_slot
  - relativist-core/src/net/core.rs::strategy_b_re_pushes_border_id_on_pop_collision
  - relativist-core/src/partition/helpers.rs::sparse_path_free_list_only_in_range
  - relativist-core/src/partition/helpers.rs::qa_d009_003_border_protected_slot_not_recycled
  - relativist-core/src/merge/core.rs::merge_combines_partition_free_lists_correctly
  - relativist-core/src/merge/core.rs::qa_d009_004_merge_deduplicates_free_list_across_partitions
  - relativist-core/tests/spec19_compactsubnet_free_list_roundtrip.rs::tcp_two_worker_partition_transfer_preserves_free_list
depends_on: [concept/agent-id-allocation, invariant/distributed-id-uniqueness, decision/free-list-not-compaction]
status: current
---

**Statement.** A free-list id names an empty slot, appears once, has no reference anywhere, and lies in its partition's id range.
The split records which agents of a partition are on a border; removing one of them in that partition does not
return its id to the free list.

**Why it matters.** The coordinator's border record says "port 0 of agent 47". If the worker reuses 47 for another symbol, the
record now means a different agent: the wrong rule fires or two unrelated wires are joined, and G1 is lost. The same hazard exists
for any border map held while workers run (delta rounds, streaming).

Consequences:

- The free list travels with the net, on the wire too. Dropping it once made only the distributed path fall back to fresh ids.
- The split fills each partition's list from its own range; the merge keeps only ids whose slot is empty in the merged net, once.
- When recycling is switched off or restricted is a policy, described in [[concept/agent-id-allocation]].

**How it is checked.** The tests above; debug builds assert no duplicate and no live slot in the list, and decoding rejects a list with
duplicates or live slots in every build.
