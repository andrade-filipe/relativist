---
type: rule
description: "Partly out of date, open the note: RPI runs Research, Plan, Implement in fresh contexts, then updates the living docs; only the implementer writes code; mandatory until 2026-12."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112,L113-L121" }, { resource: "90037db:CODING_STANDARDS.md#L1-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The researcher, planner and implementer agents and .claude/agents/README.md are gone from the tree, where .claude/ holds only settings.json (.claude/settings.json).

RPI as the mandatory way of working for every change was the rule until 2026-12; it is no longer mandatory.

Each phase runs in a fresh context and hands off through a disposable file, keeping context small and attention high.

| Agent | Phase | Writes to |
|---|---|---|
| `researcher` (`.claude/agents/researcher.md`) | map code and docs | `docs/rpi/RESEARCH.md` |
| `planner` (`.claude/agents/planner.md`) | surgical, testable plan | `docs/rpi/PLAN.md` |
| `implementer` (`.claude/agents/implementer.md`; only agent that writes code) | edit, test, verify green | `src/`, `tests/` |

Then update the living docs (spec, reference, ROADMAP as needed) per `doc-curator`, and repeat. `RESEARCH.md` and `PLAN.md` are gitignored and overwritten each cycle. Full loop: `.claude/agents/README.md`.
