---
type: rule
description: "A spec becomes short concept, precise contract, test-linked invariant or decision nodes; requirements that only restate obvious code behaviour are dropped with a reason in the ledger."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L344-L385" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- The why and the theory → a short **concept** node.
- What other code or users rely on (wire bytes, public API, CLI flags, file formats) → a precise **contract** node with examples.
- What must always hold (strong confluence, G1 `reduce_all ≅ run_grid`, pure core, …) → an **invariant** node pointing at the test or proptest that checks it. Tests are the executable spec.
- Design choices with alternatives → a **decision** (ADR).
- Requirements that only restate what the code obviously does → **dropped**, with the reason in the migration ledger.

Code and tests are the source of truth for behaviour; the KB holds what the code cannot say. The agent that writes does not verify (P5).
