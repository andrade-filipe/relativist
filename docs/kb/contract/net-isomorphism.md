---
id: contract/net-isomorphism
type: contract
title: Comparing two nets up to agent ids
aliases: [SPEC-08/R24]
modules: [relativist-core/src/bench/isomorphism.rs]
verified_by:
  - relativist-core/src/bench/isomorphism.rs::test_same_topology_different_ids
  - relativist-core/src/bench/isomorphism.rs::test_different_connectivity_not_isomorphic
  - relativist-core/src/bench/isomorphism.rs::test_different_freeport_not_isomorphic
  - relativist-core/src/bench/isomorphism.rs::test_self_loop_isomorphic
  - relativist-core/src/bench/isomorphism.rs::test_isomorphism_performance
depends_on: [concept/net-model]
status: current
---

Three checks, strongest first:

| Function | Holds when |
|---|---|
| `nets_isomorphic(a, b)` | a bijection of agent ids keeps symbols and wiring; `FreePort` ids must match as they are |
| `nets_graph_isomorphic(a, b)` | the same, but `FreePort` ids may also be renamed, consistently |
| `nets_match_counts(a, b)` | symbol counts agree; necessary, **not** proof of G1 |

None of them reads `freeport_redirects`, the wires that join two free ports: nets that differ only there compare as equal.

Use the first for results (free ports are the net's interface), the second to compare two ways of building a net.

```text
assert!(nets_isomorphic(&sequential, &distributed));
```

The search is backtracking, exponential in the worst case. So the check of a streamed or sparse **input** falls back to counts
above 5,000 agents. The check of a result does not: it runs the benchmark's own verifier at any size, unless `--skip-g1`. A canonical-form check
(Weisfeiler-Leman, 500 agents in 100 ms) was a wish of the design and was not built; the timed test covers 41 agents.
