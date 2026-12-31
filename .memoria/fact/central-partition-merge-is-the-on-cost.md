---
type: fact
description: "Centralised partition and merge is v1's fundamental O(N) coordinator cost; hierarchical merge is deferred until its benefit shows on a real LAN."
sources: [{ resource: "90037db:docs/roadmap.md#L48-L91" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The O(N) cost is the one identified by the §2.40 break-even analysis. v2 vision: hierarchical merge (associative under confluence) and distributed partition strategies. The first half, online streaming partitioning (item 2.28), is done in D-010. Hierarchical merge waits for distributed partition + delta protocol.
