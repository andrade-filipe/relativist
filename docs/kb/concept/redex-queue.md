---
id: concept/redex-queue
type: concept
title: The incremental redex queue and stale entries
aliases: [SPEC-02/R9, SPEC-02/R16, SPEC-03/R11, SPEC-00/reduction-machinery]
modules: [relativist-core/src/net/core.rs, relativist-core/src/reduction/engine.rs]
verified_by:
  - relativist-core/src/net/core.rs::test_connect_principal_enqueues_redex
  - relativist-core/src/net/core.rs::test_is_reduced_with_redex
  - relativist-core/src/reduction/engine.rs::test_reduce_step_stale_redex_discarded
  - relativist-core/src/reduction/mod.rs::count_valid_pairs_excludes_stale_after_remove_agent
depends_on: [concept/net-model, decision/incremental-redex-queue-fifo, invariant/redex-queue-validity]
status: current
---

Active pairs are found on the fly: `connect(a, b)` pushes `(id_a, id_b)` onto the `VecDeque` redex queue
when both ends are principal ports (`AgentPort(_, 0)`), so detection costs O(1) per connection and nothing
ever scans the net. The queue is a hint list, not a truth: it is **allowed to hold stale entries**, because
reducing `(a, b)` removes agents that other queued pairs still name, and a rule can rewire a principal port
without touching the queue. Validity is checked at dequeue ([[invariant/redex-queue-validity]]).

Caveat that has bitten before: **an empty queue is necessary, not sufficient, evidence of normal form.**
`is_reduced()` only tests `redex_queue.is_empty()`. For nets built through `connect` it is reliable; for nets
built by deserialization or direct mutation the queue may be incomplete. The canonical normal-form check is
to run `reduce_all` (which checks each pair it takes, both agents alive and joined by their principal ports, and
drops the stale ones in silence) and then see no valid pair; the counting helper
`count_valid_pairs` (reduction/mod.rs) prunes stale entries and is what decoders use.
