---
id: invariant/redex-queue-validity
type: invariant
title: Redex queue validity at dequeue
aliases: [SPEC-01/I4, SPEC-02/R17, SPEC-03/R19]
modules: [relativist-core/src/net/core.rs, relativist-core/src/reduction/engine.rs]
verified_by:
  - relativist-core/src/net/core.rs::test_is_valid_redex_valid
  - relativist-core/src/net/core.rs::test_is_valid_redex_agent_removed
  - relativist-core/src/net/core.rs::test_is_valid_redex_connection_changed
  - relativist-core/src/reduction/engine.rs::test_reduce_step_stale_redex_discarded
  - relativist-core/src/reduction/engine.rs::test_reduce_step_all_stale
  - relativist-core/src/reduction/rules.rs::test_interact_void_leaves_stale_redex_in_queue
depends_on: [concept/redex-queue]
status: current
---

**Statement.** A queued pair `(a, b)` is acted on only if, *at the moment it is dequeued*, both agents exist and
`ports[(a,0)] == AgentPort(b,0)`. Otherwise it is discarded silently and dequeuing continues. The queue itself may
hold stale entries at any time; only dequeue-time validity is required.

**Why it matters.** The queue is incremental and never cleaned, so stale entries are normal, not errors. Applying a
rule to a pair that no longer exists is a panic or silent corruption. Never "fix" staleness by cleaning the queue on
`disconnect` or `remove_agent`; that is the O(n) cost the design avoids.

**How it is checked.** `Net::is_valid_redex` plus the dequeue loop in `reduce_step`; `count_stale_redexes` (debug) and
`count_valid_pairs` expose the number as a diagnostic.
