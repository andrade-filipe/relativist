---
id: concept/test-strategy
type: concept
title: What the tests are meant to prove, and what runs
aliases: [SPEC-08/R1, SPEC-08/R3, SPEC-08/R4, SPEC-08/R6, SPEC-08/R22, SPEC-08/R23, SPEC-08/R25, SPEC-08/R26, SPEC-08/R27, SPEC-08/R28, SPEC-08/R29, SPEC-08/R31, SPEC-08/R32, SPEC-08/R37, SPEC-08/R38, SPEC-08/R44]
modules: [relativist-core/tests/, check.sh]
verified_by:
  - relativist-core/src/merge/grid.rs::test_g1_con_dup_border
  - relativist-core/src/merge/grid.rs::test_strict_bsp_g1_vs_sequential
  - relativist-core/src/bench/suite.rs::test_suite_correctness_holds_for_all_benchmarks
depends_on: [invariant/fundamental-property-g1, contract/net-isomorphism]
status: current
---

The aim is evidence for G1 ([[invariant/fundamental-property-g1]]) beyond what the Haskell prototype had: it compared only agent
counts or one extracted number, ran no CON-DUP in the grid and distributed almost only ERA-ERA pairs. Hence the rules for new tests:

- compare by isomorphism ([[contract/net-isomorphism]]): equal counts, or an equal extracted number, are not enough, they can hide different wiring;
- cover all six rules in distributed runs, above all CON-DUP: the only rule that adds agents, so it tests id ranges, emergent border
  redexes and multi-round merging;
- cover three workload shapes ([[concept/benchmark-metrics]]): independent, expanding, level by level;
- guard random or large nets against non-termination with a step budget, and skip (not fail) the input that exceeds it;
- anything needing Docker or several processes is `#[ignore]`d with a reason.

**What runs today.** Unit tests sit inside the modules, integration tests are flat files in `relativist-core/tests/`, and `check.sh`
runs the library tests only. CI runs the full suite weekly, then the ignored tests as best effort: a failure there does not fail
the job, so a green weekly run says nothing about them. A test that defends G1 or the core therefore belongs in
the library. Most `test_g1_*` there compare live-agent and interaction counts, not isomorphism
([[invariant/fundamental-property-g1]]). In debug builds the invariant checker runs after every `reduce_step`, so a rule that
breaks the structure is caught at that step. Wrong wiring in a well-formed net passes: only a comparison of results catches it. The four-folder layout and the global test labels of the design (`RE1`, `PB5`, `ENC-3`...) were not adopted.

**Designed, not built:** a `proptest` generator of random nets with weighted symbols (so no random-net check of confluence,
split/merge identity or G1; property tests exist for codecs, encoders and streaming construction), reduction orders other than FIFO
(the most direct check of confluence; T4/T7 have no direct test), the isolated D2 test, and an 80% coverage target as a gate.

gap: see the list above; the debug invariant checks ([[invariant/port-linearity]]) are the main net for rules that break the structure.
