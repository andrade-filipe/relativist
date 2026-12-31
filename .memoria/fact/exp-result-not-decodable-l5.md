---
type: fact
description: "`compute exp` reduces to a correct normal form but cannot print the integer, because decode_shared_chain cannot walk the cyclic shared form (limitation L5)."
sources: [{ resource: "90037db:docs/guides/church-arithmetic.md#L113-L175" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The reduction is sound; only the readback is blocked. Optimal reduction leaves a **cyclic shared form** (DUP sharing) that the current reader, `decode_shared_chain`, cannot walk. This is a known optimal-reduction readback gap, tracked as item L5 in `docs/benchmarks/limitations.md`.

`relativist compute exp 2 3` gives: 17 agents, 1 redex, 15 interactions in 0.00s, `Result: (non-decodable normal form)`, 7 final agents. The expected integer is 8.
