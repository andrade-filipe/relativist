---
type: decision
description: "Filipe Andrade Nascimento is sole maintainer and final decider (BDFL), appropriate for a young single-author project and not meant to be permanent; since 2026-12 merges into `develop` no longer wait for the maintainer."
sources: [{ resource: "90037db:GOVERNANCE.md#L1-L59" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:39Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

As of the 2026 open-source launch, the author, Filipe Andrade Nascimento, is the sole maintainer and has the final say on what gets merged, the roadmap and priorities (`docs/roadmap.md`), releases and versioning, and the formal model and its invariants (the parts that make the research claim).

That only the maintainer merges into `develop` was the rule until 2026-12: now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

The "benevolent dictator" model was chosen because it keeps the research narrative coherent in a young, single-author project. It is not meant to be permanent.

Relativist is the practical artifact of a Computer Science thesis (TCC) at Universidade Tiradentes (UNIT), advised by Yuri Faro Dantas de Sant'Anna.
