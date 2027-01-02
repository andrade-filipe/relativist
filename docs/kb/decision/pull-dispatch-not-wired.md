---
id: decision/pull-dispatch-not-wired
type: decision
title: "Pull-based chunk dispatch: designed, not wired"
aliases: [SPEC-21/R30, SPEC-21/R31, SPEC-21/R32, SPEC-21/R34, SPEC-21/R35, SPEC-21/R37d, SPEC-21/R37e, SPEC-21/R33, SPEC-21/R36, SPEC-21/R37f]
modules: [relativist-core/src/protocol/types.rs, relativist-core/src/worker.rs, relativist-core/src/coordinator.rs]
verified_by: []
depends_on: [contract/chunked-partitioning, concept/grid-cycle]
status: current
---

**State.** The `RequestWork` and `NoMoreWork` messages, a worker pull state machine and the mode resolution exist and are unit
tested. The TCP coordinator and worker do not use them: every run sends whole partitions.

**Context.** With push dispatch the coordinator must guess how much each worker takes, and uneven machines leave some idle.

**Options.** Push all partitions up front; or let workers ask for the next chunk.

**Outcome of the design.** `auto` mode: push when chunking is off, pull otherwise (the spec also wanted push for two
workers or fewer). Each worker gets a first chunk, asks with `RequestWork` after each result and gets another or `NoMoreWork`;
with fewer chunks than workers some do little, which confluence makes harmless. Push never sends `NoMoreWork`. The expected gain,
throughput with uneven workers (e.g. one 2x slower), was never measured. A pull run stays
**one** BSP round: nobody merges before every worker has seen `NoMoreWork`, which is what keeps G1 independent of arrival order.
Wiring it must also keep border-referenced ids from being recycled between chunks, tell the delta protocol's border graph about
borders found in later chunks before sending the next one, and re-dispatch the chunk of a lost worker.

gap: nothing tests pull dispatch between real processes.
