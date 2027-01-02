---
id: invariant/every-datapoint-correct
type: invariant
title: No benchmark number without a correct result
aliases: [SPEC-07/R34, SPEC-09/R4, SPEC-09/R5, SPEC-09/R36, SPEC-09/R37, SPEC-09/R37a, SPEC-09/R37b, SPEC-09/R37c, SPEC-09/R38]
modules: [relativist-core/src/bench/suite.rs]
verified_by:
  - relativist-core/src/bench/suite.rs::test_suite_correctness_holds_for_all_benchmarks
  - relativist-core/tests/spec09_bench_streaming_path.rs::it_0604_07_streaming_vs_eager_merged_net_isomorphism
depends_on: [invariant/fundamental-property-g1, contract/net-isomorphism]
status: current
---

**Statement.** Every repetition of every datapoint is checked against the sequential result, and the first failure halts the suite,
naming benchmark, size, workers, mode and repetition.

**Why it matters.** Correctness is boolean, not statistical: one wrong run in thirty is a determinism bug, and any failure voids the
whole campaign. Sequential repetitions are also checked against the first (uniqueness of the normal form, T6).

**How it is checked.** Each benchmark's `verify`: emptiness for the annihilation trio, `dual_tree` and `cascade_cross`, whose normal
form is empty; for `church_sum_of_squares` the two decoded values (not the closed
form), with an isomorphism fallback; isomorphism for the rest. With `--chunk-size`
or `--representation sparse`, the **input** net is also compared with the eagerly built one before reducing (counts only above 5,000
agents): a builder that drops a wire can still end in the right empty net.

gap: the suite test named above runs 9 of the 13 benchmarks, at size 5; not `tree_sum_balanced`, `church_mul`, `cascade_cross` or
`church_sum_of_squares`. `--skip-g1` replaces the check by symbol counts, which is not proof of G1; no test shows the suite halting on a wrong result.
