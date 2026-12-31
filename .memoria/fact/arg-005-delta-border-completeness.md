---
type: fact
description: "ARG-005 extends G1 to the SPEC-19 delta protocol via invariant INV-REC, for a static worker set and stable coordinator; its tests T6-T16 were pending."
sources: [{ resource: "90037db:docs/theory-bridge.md#L61-L80" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Source: `discussoes\argumentos\ARG-005-delta-border-completeness.md`, 2026-04-24. Moderate-Strong (class of ARG-001/ARG-003).
- Premises: ARG-001 P1-P6 plus P7 (C-DEL1 delta-reporting completeness), P8 (C-DEL2 soundness), P9 (determinism of `reconstruct`). Scope E-FAIL1: stable coordinator during R13-R15.
- Thesis: (a) R38: `reduce_all(N) ~ extract_result(run_grid_delta(N, n))` up to graph isomorphism; (b) R39: `BorderGraph.detect_border_redexes()` returns the same set as the exhaustive v1 scan; (c) R40: termination in finite rounds.
- Proof: induction on rounds; INV-REC says the distributed pair `(B_k, {N_{w,k}})` is isomorphic to a valid intermediate state `μ_k` of sequential reduction.
- Gates: SPEC-19 §3.5 R38 (G1 reformulated), R39 (D3 incremental ≡ exhaustive), R40 (D6 reformulated); closes SPEC-19 §8 OQ-1.
- Basis: DISC-011 v2 (formal pillar), DISC-013 (naming).
- Limits: static workers only (elastic is ARG-006); categorical formalization and Coq/Lean mechanization are future work; empirical signature pending (SPEC-19 T6-T16).
