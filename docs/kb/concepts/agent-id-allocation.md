---
id: concept/agent-id-allocation
type: concept
title: AgentId allocation, recycling and distributed id ranges
aliases: [SPEC-02/R2, SPEC-02/R10]
modules: [relativist-core/src/net/core.rs, relativist-core/src/partition/]
verified_by:
  - relativist-core/src/net/core.rs::create_agent_with_one_free_list_entry_recycles
  - relativist-core/src/net/core.rs::create_agent_with_empty_free_list_falls_through_to_next_id
  - relativist-core/src/net/core.rs::create_agent_recycle_does_not_grow_arena
  - relativist-core/src/net/core.rs::pop_returns_most_recently_pushed
  - relativist-core/src/net/core.rs::strategy_a_skips_pop_during_delta_round
  - relativist-core/src/net/core.rs::strategy_b_re_pushes_border_id_on_pop_collision
  - relativist-core/src/net/core.rs::r10c_protected_tombstone_on_remove_agent
depends_on: [concept/net-model, invariant/agent-id-uniqueness]
status: current
---

`AgentId` is `u32`. Ids are **recycled**: `remove_agent` pushes the id on a LIFO `free_list`; `create_agent` pops
it before falling back to a fresh id from `next_id`. (The old "monotonic, never reused" rule is retired; code
and comments that still say it are stale. Uniqueness among live agents, not monotonicity, is the invariant:
[[invariant/agent-id-uniqueness]].)

Rules for the allocator:

- **Fresh vs recycled.** Creating `k` agents of which `r` come from the free list increments `next_id` by
  exactly `k - r`. A recycled slot is fully cleared first (ports `DISCONNECTED`, `agents[id] == None`,
  `freeport_redirects` entry purged), so a stale redirect can never point at a different agent.
- **One rule may receive any mix of ids.** CON-DUP creates 4 agents and may get recycled (small) and fresh
  (large) ids in any order. Rule code and debug assertions must not assume the returned ids increase, nor form a contiguous block.
  Allowed assertions on a freshly created id: `debug_assert!(agents[new_id].is_some())` (uniqueness/post-create) and
  `debug_assert!(next_id > new_id)` (upper bound). Forbidden: anything that claims monotonicity, such as `new_id > old_max_id` or
  `new_id == next_id - 1`. `assert_next_id_valid` stays valid because free-list ids sit in `None` slots.
- **Distributed rounds.** Each worker owns a contiguous id range (`id_range`, `next_id` starts at its
  start) and a partition-local free list confined to that range; this removes post-reduction id
  remapping and keeps D4 (id uniqueness across workers). After merge, `next_id` is the maximum over partitions.
- **Border-referenced ids must not be recycled while a delta/streaming round is active**, because the
  border graph relies on slot-id stability. Default policy (`DisableUnderDelta`, "Strategy A") never pops
  during such rounds; `BorderClean` ("Strategy B") pops only ids not in the border shadow and keeps
  "protected tombstones" off the free list until the next clean boundary. `next_id` exhaustion at `u32::MAX` panics.
