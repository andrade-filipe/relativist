---
id: decision/contiguous-baseline-partitioner
type: decision
title: "Baseline partitioner: contiguous id ranges"
aliases: [SPEC-04/R22]
modules: [relativist-core/src/partition/strategy.rs]
verified_by:
  - relativist-core/src/partition/strategy.rs::test_contiguous_even_split
  - relativist-core/src/partition/strategy.rs::test_contiguous_uneven_split
depends_on: [contract/partition-strategy]
status: current
---

**Context.** Any valid allocation gives a correct result (locality plus order independence), so the first one only needs to be simple
and comparable.

**Options.** Contiguous chunks of sorted ids; grouping the two agents of each active pair (fewer first-round border redexes, but
emergent ones remain); BFS/DFS or METIS-style graph partitioning (fewer borders, not validated for interaction nets); Mackie's static
analysis of which agents will interact (approximate at best: the exact question is as hard as running the program).

**Outcome.** Sorted live ids cut into chunks of `ceil(agents / n)`: deterministic, cheap and the same as the Haskell prototype, so
results compare directly. It ignores topology and may cut many active pairs; that is accepted. Revisit when border work dominates
measurements.
