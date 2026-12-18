---
id: decision/incremental-redex-queue-fifo
type: decision
title: Incremental redex detection with a plain FIFO queue
aliases: [SPEC-03/R18]
modules: [relativist-core/src/net/core.rs, relativist-core/src/reduction/engine.rs]
verified_by: []
depends_on: [concept/redex-queue, invariant/strong-confluence]
status: current
---

**Context.** The prototype's `findRedexes` scanned every wire before every step: O(steps * wires). HVM2 detects redexes on the
fly in `link`. Distributed overhead is dominated by communication, so local reduction must not add a scan.

**Options.** (1) Global scan per step. (2) On-the-fly detection in `connect` into a single `VecDeque` (FIFO). (3) HVM2's dual
hi/lo queue: annihilation and erasure first, commutation later, which may cut peak memory by shrinking the net first.

**Outcome.** Option 2, and **no per-step O(N) scan is permitted** anywhere in the engine (a hard constraint, not a
preference). FIFO is enough because strong confluence makes order irrelevant for correctness; the hi/lo queue is a
workload-dependent optimization to add only if benchmarks show a peak-memory problem, and it would not change rule logic.
The cost of tolerating stale entries (O(1) per discard) is accepted.
