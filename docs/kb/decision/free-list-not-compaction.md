---
id: decision/free-list-not-compaction
type: decision
title: Recycle ids through a free list, do not compact
aliases: [SPEC-22/R1, SPEC-22/R5, SPEC-22/R28, SPEC-22/R31, SPEC-22/R32]
modules: [relativist-core/src/net/core.rs]
verified_by:
  - relativist-core/src/net/core.rs::create_agent_recycle_does_not_grow_arena
  - relativist-core/src/net/core.rs::removing_an_agent_keeps_the_links_between_free_ports
depends_on: [concept/agent-id-allocation]
status: current
---

**Context.** With ids that only grew, the arena of a long reduction grew with every commutation, though dead slots were available.

**Options.** (a) Compact and renumber: rewrites ports, queue, redirects and root, and invalidates ids that others hold (the border
map). About 700 lines of bug surface. (b) A stack of freed ids reused by `create_agent`: local, about 150 lines.

**Outcome.** (b), always on, no feature flag. LIFO: push and pop are
O(1), and the slot freed last is likely still in cache. It relaxed "ids are never reused" to "ids are unique among
live agents" ([[invariant/agent-id-uniqueness]]). It does not shrink the arena: annihilation-heavy nets keep dead slots, pure
expansion still grows. Id values depend on reduction order, which is fine: only the normal form is deterministic, so tests must not
assert which recycled id a rule received. Safe Rust only.

A bitmap free list for very large partitions (a `Vec` can reach 400 MB at 100M agents, a bitmap 12.5 MB; switch above 64 MB) was
planned and is not built.
