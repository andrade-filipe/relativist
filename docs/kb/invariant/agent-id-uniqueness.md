---
id: invariant/agent-id-uniqueness
type: invariant
title: AgentId uniqueness (I3')
aliases: [SPEC-01/I3', SPEC-03/R6, SPEC-22/R24, SPEC-22/R25]
modules: [relativist-core/src/net/core.rs, relativist-core/src/net/debug.rs]
verified_by:
  - relativist-core/src/net/debug.rs::test_next_id_invalid_panics
  - relativist-core/src/net/core.rs::assert_next_id_valid_preserved
  - relativist-core/src/net/core.rs::condup_4_creates_no_inter_call_monotonicity_assert
  - relativist-core/src/net/core.rs::duplicate_push_via_remove_agent_triggers_debug_assert
  - relativist-core/src/net/core.rs::validate_free_list_rejects_some_slot
  - relativist-core/src/net/core.rs::qa_d009_002_from_bytes_rejects_corrupt_free_list
  - relativist-core/src/net/core.rs::count_live_excludes_free_list_entries
depends_on: [concept/agent-id-allocation]
status: current
---

**Statement.** Each id in use belongs to exactly one live agent (`agents[id] == Some(a)` with `a.id == id`); ids in the free
list belong to no agent (`None` slot, ports `DISCONNECTED`) and appear once; and `next_id` is strictly greater than every
`AgentId` ever assigned (live, free, or freed and reassigned). Monotonic ids are *not* required: the old I3
(monotonicity) was relaxed to this to allow free-list recycling. **Recycling does not touch `next_id`**: when `create_agent`
pops an id from the free list, `next_id` is *not* incremented and the arena does not grow; only fresh allocations advance it. So
`create_agent` may return an id below `next_id`, and `next_id` stays an upper bound, not "the next id returned"
(allocator details in [[concept/agent-id-allocation]]).

**Why it matters.** An id collision corrupts the port array locally and breaks D4 (id uniqueness across partitions) in grid
runs. Because a recycled id can alias a stale reference, nothing may keep a `PortRef` or redex to a freed id alive past
its removal ([[concept/agent-id-allocation]]).

**How it is checked.** Debug `assert_next_id_valid` checks `next_id > id` for every *live* slot only; the
"ever assigned" part is not checked for ids that are no longer live. The free-list conditions (empty slot, no
duplicate) are checked by `validate_free_list` (always on at `from_bytes`) and the debug no-duplicate assertion in
`remove_agent`. During distributed execution the property holds per partition.

gap: nothing tests that a recycled id is never referenced by a stale redex-queue entry or by a surviving `PortRef`
(`assert_no_free_list_port_refs` exists as a debug check but has only synthetic-violation tests).
