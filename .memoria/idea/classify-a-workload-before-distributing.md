---
type: idea
description: "DISC-009 classifies a new workload on 5 axes and 5 yes/no questions into an operating mode and an OK/PREF/DEG/NA verdict."
serve_quando: ["I have a new problem and can't tell whether distributing it will pay off, or which execution mode suits it."]
sources: [{ resource: "90037db:docs/theory-bridge.md#L123-L149" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Replaces the 1-D A/B/C profile with 5 axes: input size, dependency structure, granularity, bottleneck location, decomposition determinism.
- Three streaming levels: rule-level, state-protocol, generation-protocol.
- Five operating modes (centralized batch, streaming generation, recipe-based, delta state streaming, pull-based) × 10 workloads, each OK/PREF/DEG/NA.
- A 5-question yes/no algorithm classifies new workloads.

Informs SPEC-14 §8, SPEC-21 Stage 0 (streaming generation), SPEC-25 Stage 0 (recipe generation), ARG-005, ARG-006.

Source (author's machine, outside the repo): `C:\Users\Filipe\Desktop\TCC_interaction_combinators_for_grid_computing\discussoes\exploracoes\DISC-009-v2-tipos-problema-streaming-batch.md`
