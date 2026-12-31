---
type: fact
description: "As of 2026-04-24, ARG-005/006 empirical tests were pending, ARG-003 coverage partial (ERA-ERA only in v1), and formalization and fairness open."
sources: [{ resource: "90037db:docs/theory-bridge.md#L237-L265" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Debt | Status | Owner | Source |
|---|---|---|---|
| ARG-005 categorical (pushout-based) formalization | open, future work | DEBATEDOR | DISC-011 v2 §1 (Perspective 1 demoted to motivation) |
| ARG-005 Coq/Lean mechanization | open, future work | n/a | ARG-005 §Limitations |
| ARG-006 coordinator replication | out of scope | n/a | ARG-006 §Limitations |
| ARG-006 Byzantine extension | out of scope | n/a | ARG-006 §Limitations |
| ARG-006 fairness for termination under adversarial churn | open, future work | n/a | ARG-006 §Limitations |
| ARG-005 empirical signature (SPEC-19 tests T6-T16) | pending, gated on SPEC-19 test execution | developer, future | SPEC-19 §8, ARG-005 §Closing |
| ARG-006 empirical signature (SPEC-20 EG-I3, EG-I5a, EG-P2, EG-P5) | pending, gated on SPEC-20 test execution | developer, future | SPEC-20 §4, ARG-006 §Closing |
| ARG-003 coverage beyond ERA-ERA, the only rule exercised in v1 distributed | partial, a strength caveat | developer, future benchmarks | ARG-003 §Forca |

This table is the canonical list for empirical-signature tests.
