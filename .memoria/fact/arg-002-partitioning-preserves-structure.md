---
type: fact
description: "ARG-002: under conditions C1-C3, `merge(split(μ)) = μ` and partition quality affects only performance, never correctness (Moderate)."
sources: [{ resource: "90037db:docs/theory-bridge.md#L12-L44" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:05Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Source: `discussoes\argumentos\ARG-002-particionamento-preserva-estrutura.md`, 2026-03-25.
- Strength: Moderate (solid for split/merge without reduction; implementation-dependent for the full cycle).
- Premises: Q1 IC-net definition; Q2 σ allocation function; Q3 bidirectional FreePort mechanism; Q4 linearity at borders; Q5/C1-C3 agent coverage, wire coverage, border bijection; Q6 interaction locality; Q7 isomorphism.
- Thesis: partitioning via σ with border wires as paired FreePorts preserves structure under C1-C3; local reduction of internal redexes equals global reduction.
- Dependents: SPEC-04, SPEC-05; underpins ARG-001 P2.
- Basis: DISC-004 v2 (+ DISC-003 v2).
