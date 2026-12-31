---
type: fact
description: "As of 2026-12-25 a `ci.yml` run took a median 1.8 min wall clock (1.6–3.6); local machine time was not measured."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L70-L79" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **GitHub**, per `ci.yml` run, wall clock: median 1.8 min over the 9 successful runs among the last 10 (1.6 to 3.6). A run repeats on each push to a PR. Other workflows were not measured.
- **Private repo**: 20 eval tasks validated 3 times each used 47 and 49 billed minutes, about 15 and 16 by the clock, because jobs run side by side.
- **Local**: machine minutes on 4 cores; nothing was timed, so only text-only work has a number.
