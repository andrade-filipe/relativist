---
id: contract/cli-net-tools
type: contract
title: reduce, inspect and generate
aliases: [SPEC-12/R18, SPEC-12/R19, SPEC-12/R23, SPEC-12/R24, SPEC-12/R25, SPEC-12/R32, SPEC-12/R33, SPEC-12/R20, SPEC-12/R21, SPEC-12/R22, SPEC-12/R26, SPEC-12/R44, SPEC-12/R44a, SPEC-12/R44b, SPEC-12/R45, SPEC-12/R46, SPEC-12/R47, SPEC-12/R27, SPEC-12/R28, SPEC-12/R29, SPEC-12/R30, SPEC-12/R31, SPEC-12/R34, SPEC-12/R35, SPEC-12/R36, SPEC-12/R37, SPEC-12/R38, SPEC-12/R38a, SPEC-12/R39, SPEC-12/R40, SPEC-12/R41, SPEC-12/R50, SPEC-12/R60, SPEC-14/R26, SPEC-14/R27]
modules: [relativist-core/src/commands.rs, relativist-core/src/io/generators.rs, relativist-core/src/config.rs]
verified_by:
  - relativist-core/src/io/generators.rs::test_generate_dispatch
  - relativist-core/src/io/generators.rs::test_ep_annihilation_zero
  - relativist-core/src/io/generators.rs::test_ep_annihilation_reduces_to_empty
  - relativist-core/src/io/generators.rs::test_dual_tree_depth_0
  - relativist-core/src/io/generators.rs::test_mixed_rules
  - relativist-core/src/io/generators.rs::test_con_dup_expansion
  - relativist-core/src/io/types.rs::test_net_summary_with_agents
  - relativist-core/src/io/generators.rs::test_ep_annihilation_con_reduces_to_empty
  - relativist-core/src/io/generators.rs::test_ep_annihilation_dup_reduces_to_empty
depends_on: [contract/net-file-formats, contract/reduction-loop]
status: current
---

They make the tool usable without a network or the benchmark suite: build a net, look at it, reduce it sequentially, compare with
the grid.

**What runs is much smaller than what was designed.**

- `reduce -i <in> [-o <out>]`: `reduce_all`, no partitioning (`local` is the grid in one process). Prints interactions and final
  agents; writes a net only with `-o`, in the format of its extension.
- `inspect -i <file>`: agents, CON/DUP/ERA counts, redexes and "Normal Form". Redexes is the **raw queue length**, so after a
  reduction or a merge stale entries can be counted ([[concept/redex-queue]]). It does not modify the file.
- `generate <example> -n <size> -o <out>`: writes one of `ep-annihilation` (ERA pairs, ends empty), `ep-annihilation-con`,
  `ep-annihilation-dup`, `con-dup-expansion`, `dual-tree` (size is the **depth**; depth 0 has no agents), `mixed-rules` (size pairs
  of **each** of the six rules, independent of each other), `erasure-propagation`, `tree-sum`, `sum-of-squares`.

The generators are plain functions shared with the benchmarks, so a CLI net and a benchmark net of the same size are the same net.
Size 0 gives an empty net, except `tree-sum` and `sum-of-squares`, which give Church(0).

**Designed, not built:** `--metrics` and `--max-interactions` (a guard, since some nets never terminate) on `reduce`, an
input-format override, wire and free-port counts or JSON output on `inspect` (`io::net_summary` computes them, the command does
not use it), a common Reduction Summary with optional speedup against a supplied baseline, and Church-numeral examples in
`generate` (use [[contract/arithmetic-nets]]).
