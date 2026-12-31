---
type: fact
description: "The W3 plan found seven places where the design does not match the repo (dead .claudeignore, a vacuous KB check, size limits); develop-merge rights were then open."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L452-L483" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Design says | Repo or docs show | Plan does |
|---|---|---|
| H3: extend `.claudeignore` | no effect in Claude Code | `Read` deny rule (Task 19) |
| K6: `CLAUDE.md` points at `AGENTS.md`; first ADR records the standard | a pointer is not read; ADRs 0001 and 0002 exist | import (20); ADR 0003 (14) |
| K2 check: `kb build && git diff --exit-code docs/README.md` | `kb build` never writes that file, so it always passes | `kb catalog --check` (9) |
| M4: one PR per cluster; M5: ~60 questions in all | data cluster has 233 requirements; pilot used 30 for one cluster | small PRs, ≥10 questions per cluster |
| Live knowledge ≤ ~40k words | at the pilot's 30% ratio the nodes alone reach ~63k | report the size; do not cut facts to fit |
| "Merge is always the maintainer's" (§7.0) | the plan first let `develop` merge on green CI plus independent review | open: decision 11; the design's rule holds until the maintainer answers |
| Live docs become KB nodes; K4, H4, Q7 | no slice owns the first; no wave has the others | H4 in P2, part of Q7 in Task 13; the rest needs issues |

Maintainer-only merge into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass (`main` and what cannot be undone still wait for the owner).
