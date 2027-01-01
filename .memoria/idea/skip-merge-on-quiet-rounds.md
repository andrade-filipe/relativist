---
type: idea
description: "On rounds with no border activity, the local `run_grid` has a branch that skips border resolution but still calls merge; the wire coordinator has no such branch, so the full merge skip is still an idea."
serve_quando: ["\"Rounds with nothing happening on the border still pay for a full merge.\""]
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:14Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Coordinator-free round (roadmap 2.34, confluence-enabled).

- Design: with no border activity, the next dispatch is the previous round's partitions verbatim.
- §2.40 projection: with 2.34 + 2.26, c_o/c_r drops to ~0.10, giving speedups 1.67/2.86/4.44 at w=2/4/8 (projected, not measured).
- SPEC-19 §3.1 R3+R4 documents the all_no_border_activity short-circuit. In `run_grid` (`merge/grid.rs`) it is gated on `coordinator_free_rounds`, `strict_bsp` and `all_no_border_activity`. It is not triggered by `every_border_has_inert_remote` (D-005 commit `434a242`), which is used only in `check_delta_convergence_post_resolve`.
- The local branch still calls `merge(plan)` and omits only border resolution.
- `--delta-mode` auto-enables `coordinator_free_rounds`, but `local` refuses that flag, so today the branch is reached only by code that builds its own `GridConfig`, such as the tests.
- Status: the roadmap of 2026-06-26 called it pending verification, with the full pathway not uniformly invoked across the coordinator FSM. In the code now, it is implemented in the local `run_grid` path and not in the wire coordinator (`protocol/coordinator.rs`), which merges every round.
