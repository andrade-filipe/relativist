---
type: fact
description: "ARG-001: for terminating nets, a structure-preserving split/reduce/remap/merge gives the sequential result for any worker count and order (Moderate-Strong)."
sources: [{ resource: "90037db:docs/theory-bridge.md#L12-L44" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:05Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Source: `discussoes\argumentos\ARG-001-confluencia-preserva-determinismo.md`, 2026-03-25.
- Strength: Moderate-Strong (theorem-backed Layer 1, engineering-verifiable Layer 2).
- Premises: P1 Lafont conditions → strong confluence; P2 split/reduce/remap/merge correctness; P3 border completeness; P4 ID consistency; P5 termination; P6 terminating-nets scope.
- Thesis: for terminating IC networks, distributed reduction with a structure-preserving protocol equals local sequential reduction, for any worker count and processing order.
- Dependents: SPEC-01 G1; SPEC-04 (split correctness); SPEC-05 (merge identity); SPEC-19 R38 (via ARG-005); SPEC-20 G1-elastic (via ARG-006).
- Basis: DISC-001 v2, DISC-003 v2.
- Limits: terminating nets only; empirical coverage dominated by the ERA-ERA rule in v1 artifacts.
