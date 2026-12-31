---
type: fact
description: "G1 is reduce_all(net) ≅ run_grid(net, n): many workers give the same net as one, and protecting it comes before anything else."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L40-L105" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:37Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Relativist is a distributed reducer for Interaction Combinators, in Rust. Its claim is correctness: reducing a net on many workers gives the same net as reducing it on one, `reduce_all(net) ≅ run_grid(net, n)`, called G1. Protect that claim before anything else.
