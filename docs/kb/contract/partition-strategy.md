---
id: contract/partition-strategy
type: contract
title: PartitionStrategy - the allocation function
aliases: [SPEC-04/R21, SPEC-04/R23]
modules: [relativist-core/src/partition/strategy.rs]
verified_by:
  - relativist-core/src/partition/strategy.rs::test_partition_strategy_object_safe
  - relativist-core/src/partition/strategy.rs::test_allocate_covers_all_agents
  - relativist-core/src/partition/strategy.rs::test_allocate_worker_ids_in_range
  - relativist-core/src/partition/strategy.rs::test_contiguous_deterministic
  - relativist-core/src/partition/strategy.rs::test_contiguous_covers_all_live
depends_on: [concept/partition-model]
status: current
---

A new partitioner implements `allocate(&net, n) -> map AgentId -> WorkerId` and nothing else in the pipeline changes. It must:

- give **every live agent** an entry, each worker id below `n` (condition C1, [[invariant/partition-conditions]]);
- be deterministic and pure, because `split` promises to be.

It need not be good for the result to be right: any allocation meeting C1 yields the same normal form. The trait stays object-safe
(`&dyn PartitionStrategy`), so the strategy can be chosen at run time.
