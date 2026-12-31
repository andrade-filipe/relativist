---
type: fact
description: "Partly out of date, open the note: RPI (Research → Plan → Implement; mandatory until 2026-12) replaced the heavier SDD pipeline; its phases run in fresh contexts and hand off only through the gitignored docs/rpi/RESEARCH.md and PLAN.md."
sources: [{ resource: "90037db:.claude/agents/README.md#L1-L60" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The RPI agents are gone from `.claude/` and `.gitignore` no longer lists `docs/rpi/`; work is now handed over through the branch and the pull request description (AGENTS.md, .gitignore).

RPI was the mandatory way of working until 2026-12; it is no longer mandatory.

RPI replaced the heavier Spec-Driven Development (SDD) pipeline used during v1 and early v2. The 12 SDD agents are frozen, read-only, under `docs/_archive/sdd-agents/`.

| Agent (`.claude/agents/`) | Writes | Reads |
|---|---|---|
| `researcher.md` | `docs/rpi/RESEARCH.md` | code, `specs/`, `docs/`, `docs/_archive/` |
| `planner.md` | `docs/rpi/PLAN.md` | `docs/rpi/RESEARCH.md` |
| `implementer.md` (the only agent that writes code) | `src/`, `tests/` | `docs/rpi/PLAN.md`, `CODING_STANDARDS.md` |

Both handoff files are disposable: gitignored and overwritten every cycle, they capture the current task, not project history, and keep permanent documentation lean.

Why fresh contexts: a long single conversation degrades (rules get skipped, earlier mistakes get anchored on). Three short single-purpose contexts joined by a written artifact let each phase reason over only what it needs.
