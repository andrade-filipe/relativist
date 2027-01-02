---
id: concept/partition-model
type: concept
title: Partitions, border wires and border redexes
aliases: [SPEC-00/distribution-terms]
modules: [relativist-core/src/partition/]
verified_by: []
depends_on: [concept/freeport-and-border, concept/net-model]
status: current
---

An **allocation function** sigma gives every live agent to exactly one worker. A **partition** is a worker's agents plus the wires
among them. A wire whose two ends get different workers is a **border wire**: each side receives `FreePort(bid)` with the same border
id, and the **border map** records `bid -> (end A, end B)`. The `PartitionPlan` holds partitions and border map and stays with the
coordinator; only partitions travel.

A boundary `FreePort(bid)` names the **wire**, not the agent that was there. When a rule consumes that agent and another takes over
the connection, the sentinel is still right. This is what lets a worker reduce without knowing the other side.

A **border redex** is an active pair whose agents sit in different partitions: no worker can reduce it, because each holds half.
It is either **pre-existing** (the split cut an active pair) or **emergent** (a local step, typically a CON-DUP commutation, connected a
principal port to a sentinel whose other end is also principal).

Which sigma is chosen changes only quality (how many borders, rounds and bytes), never the result
([[decision/contiguous-baseline-partitioner]]).
