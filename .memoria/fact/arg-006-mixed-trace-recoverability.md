---
type: fact
description: "ARG-006: reclaiming a departed worker's partition leaves the final normal form unchanged; closed for v1, delta mode conditional on ARG-005."
sources: [{ resource: "90037db:docs/theory-bridge.md#L61-L80" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Source: `discussoes\argumentos\ARG-006-mixed-trace-recoverability.md`, 2026-04-24. Moderate-Strong (class of ARG-001).
- Premises: ARG-001 P1-P6 plus P10 (idempotence of `reduce_all` over terminating intermediates; corollary of P1+P6), P11 (retained-snapshot consistency, SPEC-20 R23 + R31), P12 (mixed-trace recoverability; corollary of P1+P10).
- Thesis: re-introducing a partition reclaimed from a departed worker (timeout R18, connection loss R19, urgent `LeaveRequest` R22b) into a new round under the surviving coordinator gives a structurally identical final normal form, for any BSP × departure × reclaim trace on terminating nets. Enabled by idempotence (P1+P6) plus SPEC-20 R24c, which stops divergent partitions from merging.
- Gates: SPEC-20 §3.3 R18-R26; §3.3.5 R29/R29a; §3.7 R39 R39-G1-elastic-departure; SPEC-01 G1 in elastic mode.
- Status: closed for v1 mode; delta mode conditional on ARG-005 (via R24b-delta, gated); the R24a conservative path covers delta immediately.
- Basis: ARG-001, DISC-007 v2 (fault tolerance + confluence), DISC-011 v2 (INV-REC), DISC-013.
- Limits: coordinator replication and Byzantine faults out of scope; fairness for termination under adversarial churn open; empirical signature pending (SPEC-20 EG-I3, EG-I5a, EG-P2, EG-P5).
