---
type: fact
description: "Implementation references are HVM2 (REF-003) and INet parallelism or distribution work (REF-013 to REF-016)."
sources: [{ resource: "90037db:docs/theory-bridge.md#L150-L183" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **REF-003, Taelin 2024, HVM2:** massively parallel IC evaluator; extended IC set. Cited by all cross-cutting technique specs (AC-006–AC-008).
- **REF-013, Mackie 1997, Static Analysis of INets for Distributed Implementation:** configuration as pair (A, W); abstract interpretation for initial distribution. Cited by SPEC-04, SPEC-08.
- **REF-014, Kahl 2015, Simple Parallel Implementation of INets in Haskell:** MVar-based fine-grain parallelism; polarity model. Cited by prototype reference analyses.
- **REF-015, Mackie & Sato 2015, Parallel Evaluation of INets: Case Studies:** rule-level streaming. Cited by DISC-009 v2 (streaming level 1), SPEC-14 §8.
- **REF-016, Pinto 2000, Sequential/Concurrent Abstract Machines for INets:** cited by reference analyses.
