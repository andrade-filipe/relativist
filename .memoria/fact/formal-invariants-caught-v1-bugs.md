---
type: fact
description: "The apparent v1→v2 slowdown hid 2 latent v1 correctness bugs that 4490 benchmark runs missed; v2 is strictly more correct at ~10 % wall-clock cost on the canonical workload."
sources: [{ resource: "90037db:docs/roadmap.md#L317-L335" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The D-011 BLOCKER investigation found:

- Bug 1: `freeport_redirects` not propagated.
- Bug 2: `next_id = 0`, causing cross-partition AgentId collision.

v1's empirical test suite never detected them; the formal invariant framework (SPEC-01 I1, SPEC-22 R10/D3) did. Use for the TCC: formal IC theory gives correctness guarantees that empirical testing alone cannot, besides enabling the architectural evolutions.
