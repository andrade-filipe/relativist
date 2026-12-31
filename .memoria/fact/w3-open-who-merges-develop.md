---
type: fact
description: "Decision 11, open on 2026-12-25, on who may merge into develop; since 2026-12 GitHub merges once required checks and an automatic review pass."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L124-L153" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Maintainer-only merging into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass. `main` and what cannot be undone still wait for the owner.

As the W3 plan recorded it, open on 2026-12-25, raised by an independent review (2026-12-24). `main`: only the maintainer merges, in every option.

- **A (plan default):** only the maintainer. Design §7.0 "Merge is always the maintainer's"; decision log D2: the maintainer reviews and merges.
- **B:** anyone on green CI and an independent review (what the plan said before).
- **C (recommended):** the maintainer, or an agent on the maintainer's explicit instruction for that PR. The decision stays the maintainer's, the manual act does not; changes design §7.0 and D2.

The plan's tasks are written for the approved design and change only after the maintainer answers. No task waited on this; under A each finished PR waited for the maintainer. The draft `AGENTS.md` line "A person merges" (task 20) follows the answer.
