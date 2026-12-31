---
type: decision
description: "Partly out of date, open the note: RPI replaced the Spec-Driven Development pipeline; the 12 SDD agents are frozen read-only under docs/_archive/sdd-agents/."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112" }, { resource: "90037db:CODING_STANDARDS.md#L1-L56" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** RPI is not just optional: its agents, skills and pipeline are gone from `.claude/`, and work follows AGENTS.md with the pull request as its state (AGENTS.md, CONTRIBUTING.md).

The SDD pipeline's 12 agents: sdd-pipeline, task-splitter, test-generator, developer, reviewer, qa, spec-critic, especialista-specs, task-updater, cicd, opensource, pesquisador. Other SDD history (backlog, tests, reviews, progress, WORKFLOWS) is frozen in `docs/_archive/`. Specs are reference under RPI, not a per-change gate.

RPI as the mandatory way of working was the rule until 2026-12; it is no longer mandatory.
