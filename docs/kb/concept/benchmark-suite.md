---
id: concept/benchmark-suite
type: concept
title: What the benchmarks stress and why each exists
aliases: [SPEC-09/R2, SPEC-09/R8, SPEC-09/R9, SPEC-09/R10, SPEC-09/R11, SPEC-09/R12, SPEC-09/R13, SPEC-09/R14, SPEC-09/R15, SPEC-09/R16, SPEC-09/R17, SPEC-09/R17a, SPEC-09/R17b, SPEC-09/R17c, SPEC-09/R17d]
modules: [relativist-core/src/bench/benchmarks/, relativist-core/src/bench/mod.rs]
verified_by:
  - relativist-core/src/bench/benchmarks/cascade_cross.rs::test_cc_strict_multi_round
  - relativist-core/src/bench/suite.rs::test_get_benchmark_all_variants
  - relativist-core/src/bench/suite.rs::test_suite_correctness_holds_for_all_benchmarks
depends_on: [concept/benchmark-metrics, invariant/every-datapoint-correct]
status: current
---

The suite answers whether distribution is correct and when it pays off, and corrects the prototype's bias toward ERA-ERA. A
`Benchmark` is a parametric generator, its default sizes (on a log scale, so break-even shows) and a verifier. The size parameter
means what the benchmark says: pairs, tree depth, items or a number.

| Id | Why it is there |
|---|---|
| `ep_annihilation`, `_con`, `_dup` | independent pairs; no border while every chunk holds whole pairs (an odd chunk, as 100 pairs on 8 workers, splits some); CON (crossed) and DUP (parallel) rewiring differ and both must be exercised |
| `condup_expansion` | independent CON-DUP pairs on free ports: each pair becomes four agents and stays so. The net grows and does not shrink back: more work and also more communication |
| `dual_tree` | two trees joined at the roots, level-by-level cascade: the adversarial case, kept for honest reporting |
| `tree_sum`, `_balanced` | the prototype's sum of N ones, here `add(1, N-1)` on Church numerals and not its chain of adders, so not the same net. `_balanced` still builds the same net as `tree_sum` |
| `mixed_net` | N pairs of each of the six rules at once; it ends with the ERA agents of the erasures and the CON and DUP agents of the CON-DUP pairs, on free ports |
| `erasure_propagation` | an ERA eating a chain, as when unused subterms are collected; the result is ERA agents, not an empty net |
| `church_add`, `church_mul` | real arithmetic with a checkable value ([[concept/benchmark-metrics]] profile B) |
| `cascade_cross` | built so that with 2 workers, strict mode needs at least 2 rounds from size 2; the only one guaranteed to tell strict from lenient ([[decision/lenient-and-strict-bsp]]) |
| `church_sum_of_squares` | demonstration only, kept out of performance campaigns (yet the default, all benchmarks, runs it); squares are pre-encoded because the decoder can not read the nested sharing that composing multiplications leaves |

`ep_annihilation` and `dual_tree` have native streaming generators; the default path materializes the net first.
