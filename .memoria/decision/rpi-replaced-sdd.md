---
type: decision
description: "Partly out of date, open the note: RPI (Research → Plan → Implement with TDD) replaced the heavier Spec-Driven Development pipeline, archived read-only under `docs/_archive/`; RPI itself was mandatory only until 2026-12."
sources: [{ resource: "90037db:CONTRIBUTING.md#L53-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `researcher`, `planner` and `implementer` agents are no longer in the tree, where `.claude/` holds only `settings.json` (`.claude/settings.json`).

RPI as the mandatory way of working was the rule until 2026-12; it is no longer mandatory.

RPI is lighter than SDD and keeps changes focused.

1. Research: map affected code and relevant specs/docs into `docs/rpi/RESEARCH.md`.
2. Plan: a surgical, testable plan, including how to verify, into `docs/rpi/PLAN.md`.
3. Implement: TDD-style in `src/` and `tests/`, all gates green; then update living docs (spec invariant, reference page, ROADMAP).

It can be run manually or with the `researcher`, `planner` and `implementer` agents in `.claude/agents/`. Research before planning, plan before coding, verify before opening the PR. RESEARCH.md and PLAN.md are disposable, gitignored working notes, not deliverables.
