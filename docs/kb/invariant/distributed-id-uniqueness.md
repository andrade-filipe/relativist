---
id: invariant/distributed-id-uniqueness
type: invariant
title: Agent ids stay unique across workers
aliases: [SPEC-01/D4, SPEC-01/D4a, SPEC-01/D4d, SPEC-01/D5b, SPEC-04/R16, SPEC-04/R17, SPEC-04/R20, SPEC-05/R2]
modules: [relativist-core/src/partition/helpers.rs, relativist-core/src/net/core.rs, relativist-core/src/merge/core.rs]
verified_by:
  - relativist-core/src/partition/split.rs::test_split_id_ranges_disjoint
  - relativist-core/src/partition/helpers.rs::test_id_ranges_two_workers
  - relativist-core/src/partition/helpers.rs::test_id_ranges_eight_workers
  - relativist-core/src/partition/helpers.rs::test_id_ranges_min_chunk_size
  - relativist-core/src/partition/helpers.rs::qa_d011_bug2_dense_build_subnet_next_id_in_range
  - relativist-core/src/partition/helpers.rs::qa_d011_bug2_condup_expansion_e2e
depends_on: [invariant/agent-id-uniqueness, decision/static-id-ranges]
status: current
---

**Statement.** Partitions get disjoint id ranges, and every agent a worker creates (CON-DUP, CON-ERA, DUP-ERA) has an id from its own
range, or one recycled from an agent that same worker removed. No worker creates a reference to an agent of another partition.

**Why it matters.** The merge copies agents by id. Two agents with one id become one slot: wires are corrupted and redexes invented
or lost. This has happened: a sub-net whose `next_id` started at 0 let worker 0 allocate into its neighbour's ids.

**How it is checked.** Range tests and the regression tests above; a debug assertion stops a fresh id that leaves its range, and the
merge asserts in debug builds that ranges and live slots do not overlap.
