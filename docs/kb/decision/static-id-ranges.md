---
id: decision/static-id-ranges
type: decision
title: Give each worker its own id range instead of renaming after reduction
aliases: [SPEC-04/R18, SPEC-04/R19, SPEC-01/D4b, SPEC-01/D4c]
modules: [relativist-core/src/partition/helpers.rs]
verified_by:
  - relativist-core/src/partition/helpers.rs::test_id_ranges_nonzero_base
  - relativist-core/src/partition/helpers.rs::test_id_ranges_last_worker_extends_to_max
depends_on: [concept/agent-id-allocation]
status: current
---

**Context.** Workers create agents concurrently and the merge must not see two agents with one id.

**Options.** (a) Renumber new agents after reduction, as the Haskell prototype did (`remapAllPartitions`): an O(agents) phase every
round that must rewrite ports, queue and ids consistently, and a known source of collisions. (b) Reserve a disjoint range per worker
before reduction, like HVM4's per-thread banks: no coordination, O(1) allocation.

**Outcome.** (b). Ranges start at the net's `next_id`; each has `max(100_000, 10 x next_id)` ids and the last one runs to `u32::MAX`.
Dividing the whole `u32` space evenly was dropped: the arena is indexed by id, so far-away ids cost multi-billion-slot arrays.
Any renaming scheme brought back must be a bijection applied to every reference.
