---
id: contract/delta-round
type: contract
title: A delta round - apply order, minting, rejection and convergence
aliases: [SPEC-19/R4, SPEC-19/R12b, SPEC-19/R15, SPEC-19/R16, SPEC-19/R17, SPEC-19/R23, SPEC-19/R23a, SPEC-19/R24, SPEC-19/R25, SPEC-19/R26, SPEC-19/R27, SPEC-19/R28, SPEC-19/R29, SPEC-19/R30, SPEC-19/R33, SPEC-19/R33b, SPEC-19/R33c, SPEC-19/R40, SPEC-19/R48a, SPEC-19/R48b]
modules: [relativist-core/src/worker.rs, relativist-core/src/merge/grid.rs, relativist-core/src/merge/border_graph.rs, relativist-core/src/protocol/types.rs]
verified_by:
  - relativist-core/src/worker.rs::ut_0402_05_rejects_duplicate_source_port_case_5_via_hashset_pre_pass
  - relativist-core/src/worker.rs::ut_0402_07_rejects_zero_arity_case_7_before_minting
  - relativist-core/src/worker.rs::ut_0402_08_empty_local_wiring_is_legal_r48b
  - relativist-core/src/worker.rs::ut_0402_09_r24_ordering_invariant_no_reduce_all_inside_loop
  - relativist-core/src/worker.rs::ut_0402_10_echo_slot_zero_semantics_r24_1_6c
  - relativist-core/src/merge/grid.rs::check_delta_convergence_false_on_graph_redex
  - relativist-core/src/merge/grid.rs::run_grid_delta_respects_max_rounds_cap
  - relativist-core/src/merge/grid.rs::run_grid_delta_final_collect_remaining_borders
depends_on: [concept/delta-protocol, decision/coordinator-resolves-borders]
status: current
---

Runs only in process ([[concept/delta-protocol]]). A change here changes the wire format.

**`RoundStart`** is applied in this order, all before `reduce_all`: border deltas, removal of resolved borders, new borders,
local reconnections, then each commutation request. Reducing in the middle would consume agents that are not yet wired.

**Minting.** A request lists one symbol per new agent (never empty). The worker creates all of them, then applies the wiring
in the order sent with `Net::connect`; a target id at or above `u32::MAX - 10_000` is a marker for "sibling slot n". Two new
principals wired together are reduced in the same round. The echoed id is the one from creation, even if reduction then
consumed the agent. There is **one echo per new agent**, its request id re-encoded with the slot number, because the border
graph matches mints slot by slot.

**Rejected** (the round returns an error and no result): empty symbol list, source slot or port out of range, marker out of range,
the same source port twice (`connect` would silently keep the last), a `FreePort` target (cross-partition wires are new
borders). The empty list and the duplicate are checked before any wiring. An exhausted id range also ends the round with an
error. Empty wiring is legal; an unknown concrete id only warns.

**`RoundResult`** carries only the border ends that changed since the last report (the worker keeps the previous index),
statistics, an activity flag and the minted ids. An erased end is reported as `DISCONNECTED`; a border gone on both sides is
removed, as is one consumed by annihilation.

**Convergence:** no local interaction in the round, no active pair in the graph, no border still waiting for minted ids, and no worker flagging
a principal border end (ignored only when its remote end can never become principal). `max_rounds` also ends in final
collection, with `converged = false`. Final collection is `FinalStateRequest`, each worker's whole partition back, and one
merge. Terminating nets terminate: their total number of interactions is finite.

Under streaming, borders created by later chunks must be added to the graph before the next dispatch, or cross-chunk pairs
are missed. The method exists (adding a known border leaves it untouched); no run path calls it yet.
