---
id: concept/interaction-combinators
type: concept
title: Interaction Combinators - the properties the design leans on
aliases: [SPEC-00/formal-properties]
modules: [relativist-core/src/net/, relativist-core/src/reduction/]
verified_by: []
depends_on: [concept/net-model, contract/interaction-rules]
status: current
---

Lafont's system of three symbols (CON, DUP, ERA) and six rules. Relativist reduces it, and not a richer calculus, for these properties:

- **Universality** (Lafont 1997, Th. 1): any interaction system translates into these combinators, keeping complexity up to a
  constant factor and the degree of parallelism.
- **Linearity:** in a rule each context port appears once on each side, so nothing is copied or discarded implicitly and no
  garbage collector is needed; duplication and erasure are explicit agents. In the net, each port has exactly one wire.
- **Binary interaction and no ambiguity:** rules fire only between principal ports, at most one rule per symbol pair.
- **Locality:** a step reads and writes only the two agents and their neighbours, never another active pair. A worker can therefore
  reduce a cut-out piece of a net on its own.

Together they give [[invariant/strong-confluence]], the base of [[concept/distributed-determinism]].

Terms the code does not define: a **vicious circle** is a closed path through principal ports only. A **reduced net** has neither
active pair nor vicious circle, so it is stronger than **normal form** (no active pair). A **terminating net** is one that has a
normal form.
