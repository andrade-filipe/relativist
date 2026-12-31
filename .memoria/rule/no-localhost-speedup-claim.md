---
type: rule
description: "The TCC must not claim a localhost speedup; present localhost as the lower bound and a control for protocol overhead, and project the WAN crossover."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L141-L162,L179-L207,L224-L261" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:29Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Do not claim a speedup on localhost. It is the wrong regime for judging distributed savings.
- Present it as the lower bound and a control for protocol overhead, project the WAN crossover (ARG-006 / ARG-007 do so conceptually; the baseline feeds the c_o / c_r computation), and defer weak scaling across hosts to Phase 3 LAN.

Why: on localhost bytes are free and v2's CPU cost is not. On a real WAN link, where v1 would push 41 MB per round through a bottlenecked pipe, v2's 28.7 MB through the same pipe, plus faster CPU on both ends, should win. This is a projection, not a measurement.
