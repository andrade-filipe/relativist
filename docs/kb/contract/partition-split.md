---
id: contract/partition-split
type: contract
title: split - what a PartitionPlan promises
aliases: [SPEC-04/R1, SPEC-04/R2, SPEC-04/R3, SPEC-04/R4, SPEC-04/R5, SPEC-04/R11, SPEC-04/R24, SPEC-04/R28, SPEC-01/D1e]
modules: [relativist-core/src/partition/split.rs, relativist-core/src/partition/helpers.rs]
verified_by:
  - relativist-core/src/partition/split.rs::test_split_trivial_single_partition
  - relativist-core/src/partition/split.rs::test_split_trivial_preserves_redexes
  - relativist-core/src/partition/split.rs::test_split_more_workers_than_agents
  - relativist-core/src/partition/split.rs::test_split_border_map
  - relativist-core/src/partition/split.rs::test_split_free_port_index
  - relativist-core/src/partition/split.rs::test_split_redex_filtering
  - relativist-core/src/partition/split.rs::test_split_root_only_in_owner_partition
  - relativist-core/src/partition/helpers.rs::build_subnet_queues_only_pairs_with_both_agents_here
depends_on: [concept/partition-model, contract/partition-strategy, invariant/partition-conditions]
status: current
---

`split(net, n, strategy)` consumes the net and returns `n` partitions plus the border map. It is a pure function of the net and the
strategy: no clock, randomness or outside state.

- `n == 0` panics. `n == 1` moves the whole net into one partition with no borders and the full id range; the strategy is not called.
- With more workers than agents the surplus partitions are empty.
- Every cut wire becomes `FreePort(bid)` on both sides, listed in `borders` and in each side's `free_port_index`
  ([[invariant/border-ids]]). Pre-existing free ports stay where their agent goes.
- A partition's redex queue holds only pairs whose **two** agents are in it. Cut pairs are recovered by the merge.
- `root` goes only to the partition that owns the root agent; the others get `None`.
- Each partition gets an exclusive id range. A sub-net is indexed by the original
  ids; when its highest id + 1 exceeds 4 times its live agents it is built sparse first and then densified.
- Cost is meant to be linear in agents and wires (no test measures it).

```text
let plan = split(net, 4, &ContiguousIdStrategy);   // plan.partitions.len() == 4
```
