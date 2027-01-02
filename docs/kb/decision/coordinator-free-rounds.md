---
id: decision/coordinator-free-rounds
type: decision
title: Skip border resolution when no worker has an active border end
aliases: [SPEC-19/R1, SPEC-19/R2, SPEC-19/R3, SPEC-19/R5, SPEC-19/R6, SPEC-19/R7, SPEC-19/R41, SPEC-19/R43, SPEC-19/R44]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/merge/types.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::it_0349_05_no_border_endpoints_reports_false
  - relativist-core/src/merge/grid.rs::qa_probe_d_lenient_mode_ignores_coordinator_free_flag
  - relativist-core/src/merge/grid.rs::ut_0351_06_run_grid_terminates_on_global_normal_form
  - relativist-core/src/merge/grid.rs::ut_0351_10_run_grid_equivalence_no_border_activity_workload
depends_on: [concept/grid-cycle, decision/lenient-and-strict-bsp]
status: current
---

**State.** No command uses it. Workers do report the flag over TCP, and the TCP coordinator does not read it. The skip
exists only in the in-process `run_grid`, needs `coordinator_free_rounds` **and** `strict_bsp`, and still merges: only the
border resolution is left out. Delta mode sets the option, but the delta loop has no such skip. It was designed as a layer of
its own (no new messages), to be measured apart from the delta protocol.

**Context.** A border pair needs a principal port on both sides. If no worker has one on any border end, no border pair can
exist this round, and merging to look for one is wasted.

**Options.** Always merge and redistribute; or have each worker report "some border end of mine is principal" and skip when
all say no.

**Outcome.** The flag, computed after the index rebuild (a stale index would lie). It is conservative: one side may be
principal with no pair. By strong confluence the skip cannot change the result. All flags false and no local interaction
means normal form. Lenient mode already finishes in one round, so it ignores the option.
