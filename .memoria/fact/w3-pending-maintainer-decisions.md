---
type: fact
description: "W3 decisions 1–6 and 8–10 carry plan defaults awaiting the maintainer; nothing paid runs without an explicit OK with cost shown."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L124-L153" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

As of 2026-12-25.

| # | Decision | Default |
|---|---|---|
| 1 | Accept or reject the 7 `dropped` rows of the pilot (task 8) | none: tasks 15–18 and 21 wait |
| 2 | Pilot then baseline, one OK each with cost shown (6, 7) | none: nothing paid runs |
| 3 | Trials per task | 5, same in baseline and gate; decision 13 may change it |
| 4 | Three packages or one campaign per slice | three: cheaper, but *worse* does not say which part did it |
| 5 | What an *inconclusive* verdict allows; fix it before the first gate | merge if no secondary metric shows a regression |
| 6 | Agent-session budget for M4 and M5 | approve one PR (SPEC-04), read its cost, then the rest |
| 8 | Publishing the site and from which branch (task 12) | from `develop`, after the maintainer sees the local build |
| 9 | Where decisions live | project and process in `docs/adr/`; engine design in `docs/kb/decision/` |
| 10 | H1: archive folder or delete | delete: git history and tag `sdd-archive-2026-12` keep the files |

Decisions 11, 13 and 14 were also open; each has its own note.
