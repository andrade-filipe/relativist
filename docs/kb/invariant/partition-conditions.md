---
id: invariant/partition-conditions
type: invariant
title: Partitioning conditions C1-C3 and exclusive ownership
aliases: [SPEC-04/R6, SPEC-04/R7, SPEC-04/R8, SPEC-04/R9, SPEC-04/R10, SPEC-04/R14, SPEC-01/D1a, SPEC-01/D1b, SPEC-01/D1c, SPEC-01/D1d, SPEC-01/D5, SPEC-01/D5a]
modules: [relativist-core/src/partition/]
verified_by:
  - relativist-core/src/partition/split.rs::test_split_c1_coverage
  - relativist-core/src/partition/split.rs::test_c1_rejects_agent_in_two_partitions
  - relativist-core/src/partition/split.rs::test_c1_rejects_agent_missing_from_all_partitions
  - relativist-core/src/partition/split.rs::test_c3_rejects_border_in_one_partition
  - relativist-core/src/partition/split.rs::test_c3_rejects_border_twice_on_same_worker
  - relativist-core/src/partition/helpers.rs::test_classify_wires_no_duplicate_borders
  - relativist-core/src/partition/helpers.rs::test_build_subnet_internal_wire
  - relativist-core/src/partition/helpers.rs::test_build_subnet_border_wire
depends_on: [concept/partition-model, invariant/port-linearity]
status: current
---

**Statement.**
- **C1 (agents):** every live agent is in exactly one partition: none lost, none copied.
- **C2 (wires):** every wire is exactly one of internal (kept unchanged in one partition), interface (kept with its free port,
  beside its agent) or border (a sentinel pair).
- **C3 (bijectivity):** each border id appears in exactly two different partitions, once in each, and each sentinel has one wire.

**Why it matters.** These are what make the merge able to rebuild the net ([[invariant/split-merge-identity]]). An agent in two
workers could be consumed twice; a lost one leaves a redex never reduced; an ambiguous border cannot be reconnected.

**How it is checked.** Debug builds assert C1 and C3 before `split` returns.

gap: there is no C2 assertion; wire coverage rests on the sub-net and round-trip tests.
