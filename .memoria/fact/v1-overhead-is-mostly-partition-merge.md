---
type: fact
description: "About 80% of v1 overhead is partition+merge (2.78–2.80×) and only ~20% TCP transport (1.16–1.20×), so wire optimisation alone cannot reach break-even."
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Paired measurements at identical scales, `ep_con`, w=2:

| Component | Factor | Compared |
|---|--:|---|
| Distribution (partition+merge) | 2.78–2.80× | Phase 1 local / sequential |
| Transport (serde+TCP) | 1.16–1.20× | Phase 2 TCP / Phase 1 local |
| Total | 3.22–3.35× | Phase 2 TCP / sequential |

The partition/merge architecture must change; optimising the wire protocol is not enough.
