---
type: fact
description: "The theory rests on Lafont 1997 (REF-002: strong confluence, universality), with REF-001, 005, 006 and 018 supporting; 18 references in all."
sources: [{ resource: "90037db:docs/theory-bridge.md#L150-L183" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

18 references (8 essential, 8 useful, 2 marginal). Under the thesis folder: reading cards `biblioteca\fichas\REF-NNN_*.md`, BibTeX `biblioteca\referencias.bib`, PDFs `references\`.

- **REF-001, Lafont 1990, Interaction Nets:** linearity, binary interaction, locality. Cited by SPEC-00, SPEC-01, most foundational prose.
- **REF-002, Lafont 1997, Interaction Combinators (fundamental):** Proposition 1 p.73 (strong confluence with auto-interaction); Theorem 1 (universality of γ/δ/ε). Cited by all specs, ARG-001, 002, 003, 005, 006.
- **REF-005, Mackie & Pinto 2002, Encoding Linear Logic with IC:** cut elimination; multiplexing/packing nets; Lemma 2.1 (normal-form uniqueness in terminating nets). Cited by ARG-001 P5, DISC-012 v2.
- **REF-006, Mazza & Ross 2012, Full Abstraction for Set-Based Models:** semantic completeness of IC. Cited by TCC §2.1.
- **REF-018, Arrighi et al. 2024, Space-Time Deterministic Graph Rewriting:** confluence alone is insufficient for non-terminating distributed computations, which motivates scope P6. Cited by ARG-001 P6, TCC §5.
