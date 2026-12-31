---
type: decision
description: "Distribution is correct because Lafont IC is strongly confluent, with partition and merge engineered to preserve net structure so G1 holds for terminating nets."
sources: [{ resource: "90037db:docs/theory/interaction-combinators.md#L69-L106" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Strong confluence (Lafont 1997, invariant T4, "diamond property"): two non-overlapping active pairs reduce in either order to the same net. So a terminating net has a unique normal form (T6) and an invariant total interaction count (T7), independent of reduction order, and so of who reduces what, or where: work can be split across machines, reduced independently and merged.

G1: `reduce_all(net) ≅ run_grid(net, K)` for any terminating net and any number of workers K (≅ = graph isomorphism modulo agent renaming). Confluence is the engine; the distribution protocol, partition (SPEC-04) plus merge (SPEC-05), is engineered to preserve net structure so G1 holds. Full invariant ladder T/D/I/G: `docs/theory/invariants.md`; thesis argument ARG-001 (confluence) via `docs/theory-bridge.md`.
