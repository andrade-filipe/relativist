---
id: concept/distributed-determinism
type: concept
title: Why a distributed run gives the sequential result
aliases: [SPEC-00/premises]
modules: [relativist-core/src/merge/, relativist-core/src/partition/]
verified_by: []
depends_on: [invariant/strong-confluence, invariant/fundamental-property-g1]
status: current
---

The claim [[invariant/fundamental-property-g1]] follows from a chain of premises. A change that breaks a link breaks the claim.

| Premise | Says | Held by |
|---|---|---|
| P1 | linearity, binary interaction, no ambiguity: disjoint pairs commute (a theorem, nothing to implement) | [[invariant/strong-confluence]] |
| P2 | split then merge is the identity; a local step equals the global step; ids cannot collide | [[invariant/split-merge-identity]], [[invariant/local-reduction-equivalence]] |
| P3 | no border redex is lost, including those created during reduction | [[invariant/border-redex-completeness]] |
| P4 | ids stay unique across workers | [[invariant/distributed-id-uniqueness]] |
| P5 | the round loop ends (follows from P1-P4) | [[invariant/grid-termination]] |
| P6 | scope: only nets that have a normal form | [[invariant/strong-confluence]] |

**Assumptions of the argument** (the ideal scenario it was written for): messages arrive intact and in order, workers are
cooperative and do not send corrupt data, memory is sufficient (CON-DUP can expand a net a lot), and no global clock or ordering
between workers is needed (Lafont: time is relativistic). Authentication only decides who may join; it changes no invariant.
Fault tolerance is outside this argument.

**Rejected as invariants**, because they are false: "the number of free ports is constant" (border sentinels come and go), "the net
only shrinks" (CON-DUP grows it, and arithmetic nets grow a lot before collapsing), "the number of rounds is fixed" (confluence fixes
the result, not the path).
