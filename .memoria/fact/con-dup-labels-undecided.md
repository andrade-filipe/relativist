---
type: fact
description: "Labelled CON/DUP for HVM2/Bend compatibility is decision pending; Relativist stays pure Lafont IC (3 symbols, no labels) for now."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L59-L88" }, { resource: "90037db:docs/roadmap.md#L302-L316" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

HVM2/Bend uses u16 labels to separate CON/DUP "scopes": same-label pairs annihilate, different-label pairs commute. Without labels CON+CON always annihilates. Labels are required for non-trivial Bend programs.

It is an architectural fork, not an increment: it touches the Symbol representation, all 6 rules, redex identification (T3), wire protocol, serialization, ~690 existing tests plus new ones, and ARG-001 (needs a confluence citation for labelled IC, e.g. Mazza 2006). Estimated ~1000+ LoC plus a formal invariant revision.

If HVM/Bend compatibility is prioritised, labels let `LambdaEncoder` work for non-trivial programs. Otherwise they are not needed, and the HVM bridge stays limited.
