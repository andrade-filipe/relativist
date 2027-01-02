---
id: invariant/delta-border-equivalence
type: invariant
title: The delta loop finds every border pair a full merge would find
aliases: [SPEC-19/R11, SPEC-19/R12, SPEC-19/R38, SPEC-19/R39]
modules: [relativist-core/src/merge/border_graph.rs, relativist-core/src/merge/grid.rs]
verified_by:
  - relativist-core/src/merge/border_graph.rs::apply_delta_principal_to_principal_marks_redex
  - relativist-core/src/merge/border_graph.rs::apply_delta_principal_to_aux_clears_redex
  - relativist-core/src/merge/grid_delta_integration_tests.rs::run_grid_delta_result_matches_run_grid_under_both_strict_modes
  - relativist-core/src/merge/grid_delta_integration_tests.rs::ut_d005_09_run_grid_delta_con_dup_converges_after_promotion
depends_on: [invariant/fundamental-property-g1, invariant/border-redex-completeness]
status: current
---

**Statement.** In delta mode G1 still holds: at every round, the border graph plus the workers' partitions describe, up to id
renaming, a net that sequential reduction can reach, and the graph flags the same border pairs an exhaustive scan would.

**Why it matters.** No one holds the whole net between rounds. A border change that a worker fails to report, or reports
wrongly, is a redex lost silently: the run "converges" to a net that is not in normal form.

**Premises.** Workers report every border change, and only real ones; rebuilding the net from graph and partitions is
deterministic; terminating nets; the coordinator stays up while it resolves. It also needs border-referenced ids not to be
recycled during a delta round ([[concept/agent-id-allocation]]), or a slot could name another agent when the coordinator
acts on it.

**How it is checked.** The border graph unit tests, and in-process delta runs compared with `run_grid` on two-agent nets, one
per rule.

gap: the argument is on paper, not machine-checked; no property test over random nets, no per-round comparison of the graph with
a full merge, and no run over a network.
