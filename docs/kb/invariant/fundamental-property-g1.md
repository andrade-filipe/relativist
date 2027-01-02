---
id: invariant/fundamental-property-g1
type: invariant
title: G1 - the grid result equals the sequential result
aliases: [SPEC-01/G1, SPEC-00/isomorphism, SPEC-00/fundamental-property]
modules: [relativist-core/src/merge/grid.rs, relativist-core/src/bench/isomorphism.rs]
verified_by:
  - relativist-core/src/merge/grid.rs::test_g1_era_era
  - relativist-core/src/merge/grid.rs::test_g1_con_con
  - relativist-core/src/merge/grid.rs::test_g1_dup_dup
  - relativist-core/src/merge/grid.rs::test_g1_con_era
  - relativist-core/src/merge/grid.rs::test_g1_con_dup_border
  - relativist-core/src/merge/grid.rs::test_g1_four_workers
  - relativist-core/src/merge/grid.rs::test_g1_empty_net
  - relativist-core/src/merge/grid.rs::test_strict_bsp_g1_vs_sequential
  - relativist-core/src/merge/grid.rs::test_strict_bsp_g1_vs_lenient
  - relativist-core/src/protocol/coordinator.rs::strict_mode_ends_when_the_only_redex_is_on_the_border
  - relativist-core/src/bench/isomorphism.rs::test_same_topology_different_ids
  - relativist-core/src/bench/isomorphism.rs::test_different_connectivity_not_isomorphic
  - relativist-core/src/bench/isomorphism.rs::test_different_freeport_not_isomorphic
depends_on: [invariant/strong-confluence, invariant/split-merge-identity, invariant/border-redex-completeness, invariant/distributed-id-uniqueness]
status: current
---

**Statement.** For every terminating net and every `n >= 1`, in lenient and strict mode: `reduce_all(net) ≅ run_grid(net, n)`, with the
same total and per-rule interaction counts.

**Isomorphic** means there is a renaming of `AgentId`s preserving symbols and every connection. Ids are arbitrary labels. Free ports
are the net's interface and are **not** renamed by the checker (`nets_isomorphic`).

**Why it matters.** It is the project's one claim ([[concept/distributed-determinism]]); everything else serves it.

**How it is checked.** Grid runs against sequential runs. For arithmetic nets, comparing the decoded numbers is the simplest
end-to-end check. Counting agents by symbol alone (`--skip-g1`) is not a proof.

gap: most `test_g1_*` in `merge/grid.rs` compare live-agent count and total interactions, not isomorphism; the isomorphism check runs
in one coordinator test and in some benchmarks. The `isomorphism.rs` tests check the checker, not G1.
