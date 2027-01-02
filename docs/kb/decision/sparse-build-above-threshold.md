---
id: decision/sparse-build-above-threshold
type: decision
title: Build a partition sparse only when the dense arena would be mostly holes
aliases: [SPEC-22/R11, SPEC-22/R13, SPEC-22/R14, SPEC-22/R16, SPEC-22/R17, SPEC-22/R18, SPEC-22/R19, SPEC-22/R20, SPEC-22/R21, SPEC-22/R23, SPEC-22/R29, SPEC-22/R22, SPEC-22/R22a, SPEC-22/R30, SPEC-22/R26]
modules: [relativist-core/src/partition/helpers.rs, relativist-core/src/net/sparse.rs]
verified_by:
  - relativist-core/src/partition/helpers.rs::sparse_path_taken_above_threshold
  - relativist-core/src/partition/helpers.rs::dense_path_taken_below_threshold
  - relativist-core/src/partition/helpers.rs::sparse_build_false_above_threshold_rejects
  - relativist-core/src/partition/helpers.rs::sparse_build_default_is_true
  - relativist-core/tests/d011_partition_perf_witness.rs::d011_witness_partition_dense_branch_for_healthy_workload
  - relativist-core/tests/spec22_sparse_net_dual_tree_bench.rs::break_even_is_between_two_and_a_half_and_four_and_a_half_slots
  - relativist-core/src/net/core.rs::behaviorally_equal_returns_true_for_same_live_set_different_arena_len
  - relativist-core/src/net/core.rs::to_sparse_does_not_carry_free_list
  - relativist-core/src/net/sparse.rs::qa_d009_005_to_dense_rejects_attacker_max_id
  - relativist-core/src/net/sparse.rs::era_aux_ports_not_inserted_on_connect
  - relativist-core/src/net/core.rs::count_live_excludes_free_list_entries
depends_on: [contract/partition-split, contract/net-operations]
status: current
---

**Context.** The dense arena is indexed by id, so a worker holding few agents with high ids allocates mostly holes. This happens
when commutations push `next_id` far past the survivors and a later split hands those to one partition (the case: a 100M-slot
arena for 10M live agents, about 800 MB, on a 2 GB coordinator).

**Options.** Always dense; always `SparseNet` (hash maps, memory proportional to live agents); or choose per partition.

**Outcome.** Choose at build time, once: sparse, then converted to dense, when `max live id + 1 > 4 x live agents`. (An empty
partition also takes the sparse path, which keeps its id range.) Reduction may grow the arena afterwards; nothing re-checks.

- The metric is the arena the dense path would really allocate. It first used the size of the planned id range (at least 100,000),
  which sent healthy partitions down the sparse path: `ep_annihilation_con 5M`, 2 workers, went from 12 s to 22 s. Hence sparse is
  **forbidden** below the threshold.
- 4 is a margin: `SparseNet` is *larger* than a dense net without holes, and breaks even between 2.5 and 4.5 slots per live agent.
- `sparse_build = false` does not force dense: above the threshold it returns `DenseAllocationExceedsThreshold`.
- The dense form is what reduces: hashing costs 5 to 10 times an index, so `reduction/` must not use `SparseNet`.
- `to_dense` returns an error above 2^24 slots (an attacker-sized `max id` must not allocate gigabytes). Given an id range it puts
  only that range's holes on the free list.
- A round trip preserves behaviour, not array lengths (trailing empty slots are trimmed): compare with `is_behaviorally_equal`.
  `to_sparse` drops the free list.

Like the dense net, `SparseNet` keeps the redirects map, so the merge loses no border state; it has no entries for ERA auxiliaries.
