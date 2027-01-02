---
id: contract/free-port-index
type: contract
title: free_port_index - rebuilt after local reduction
aliases: [SPEC-04/R13, SPEC-05/R20, SPEC-05/R22]
modules: [relativist-core/src/merge/helpers.rs, relativist-core/src/partition/types.rs]
verified_by:
  - relativist-core/src/merge/helpers.rs::test_rebuild_one_boundary_freeport
  - relativist-core/src/merge/helpers.rs::test_rebuild_multiple_boundary_freeports
  - relativist-core/src/merge/helpers.rs::test_rebuild_excludes_lafont_freeports
  - relativist-core/src/merge/helpers.rs::test_rebuild_excludes_disconnected
  - relativist-core/src/merge/helpers.rs::test_rebuild_skips_removed_agents
  - relativist-core/src/merge/grid.rs::test_g1_freeport_redirect_regression
depends_on: [invariant/border-ids, decision/lazy-free-port-index]
status: current
---

Each partition maps `border id -> the local end of that border`, so the merge finds an end by lookup instead of scanning every wire
(the Haskell prototype scanned them all for each border).

Rules change what hangs on a sentinel, so **after local reduction and before merge the index must be rebuilt**
(`rebuild_free_port_index(subnet, border_id_start, border_id_end)`). Three cases must come out right: a rule **reconnected** the
sentinel to another agent; an erasure **moved** it to one of the new ERA agents; a CON-DUP **handed** it to one of the four new agents.
A fourth is easy to miss: a rule may tie a sentinel to another free port, which has no slot in the port array; the rebuild reads it
from `freeport_redirects`, and an agent end, when present, wins.

Only ids in the border range enter the index.
