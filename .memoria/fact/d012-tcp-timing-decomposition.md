---
type: fact
description: "D-012 restored compute_time_secs, network_time_secs and mips_mean on every TCP-mode row of the canonical baseline."
sources: [{ resource: "90037db:README.md#L83-L94" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Wall time in the canonical baseline is decomposed into compute, network and merge, so analysis can target where each millisecond goes. D-012 populated `compute_time_secs`, `network_time_secs` and `mips_mean` for every TCP-mode row.
