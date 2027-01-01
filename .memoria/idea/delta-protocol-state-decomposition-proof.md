---
type: idea
description: "DISC-011 v2 proves the delta protocol's distributed state equivalent to the net, conditional on complete (C-DEL1) and sound (C-DEL2) delta reporting."
serve_quando: ["I am changing what workers report as deltas and need to know what keeps the distributed state equal to the real net."]
sources: [{ resource: "90037db:docs/theory-bridge.md#L123-L149" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Formalizes (B, {N_w}) ~ N via Q-DEC1 (structural isomorphism at convergence).
- Preservation under reduction: Theorem **(INV-REC)**, by induction on rounds, conditional on C-DEL1 and C-DEL2.
- Five CON-DUP sub-cases treated individually (§4.2-bis); sanity check n=1 (§4.4).
- Unique up to isomorphism given 3 fixings (σ, bid, orient).

Informs ARG-005, SPEC-19 §3.5, SPEC-19 §8 OQ-1.

Source (author's machine): `C:\Users\Filipe\Desktop\TCC_interaction_combinators_for_grid_computing\discussoes\exploracoes\DISC-011-v2-distributed-state-decomposition.md`
