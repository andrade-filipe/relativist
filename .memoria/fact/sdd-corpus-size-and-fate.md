---
type: fact
description: "Measured 2026-12-17, specs are ~280 k tokens and the archive ~1.7 M; the target is ≤ ~40 k words of live knowledge (a hypothesis M6 measures), and frozen article evidence stays untouched."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L344-L385" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Source | Files | Words | ≈ Tokens | Fate |
|---|---|---|---|---|
| `docs/specs/` (SPEC-00…27), 1,044 `**Rn.**` requirements | 29 | 212,728 | ~280 k | distilled into nodes, then removed; each requirement maps to contract, invariant, test, or dropped with a reason |
| `docs/_archive/` (backlog, QA, reviews, handoffs, plans, SDD agents) | 1,146 | 1,256,349 | ~1.7 M | not migrated; decisions still in force mined into ADRs, the rest removed |
| Live docs (`architecture`, `reference`, `guides`, `operations`, `benchmarks`, `theory`, `analysis`, `demos`) | 28 | ~38,500 | ~50 k | rewritten into node types; benchmark campaign data stays |
| `.claude/` (RPI and SDD-era agents, skills, packs) | 30 | 20,832 | ~28 k | rewritten to read the KB; a harness change measured against the W2 baseline |
| `reproduce_article/`, `docs/article_read_only/` | — | — | — | untouched: frozen evidence of the published article |

Size target: whole live knowledge ≤ ~40 k words (≈80% less than the specs alone) with no loss of a contract or invariant.
