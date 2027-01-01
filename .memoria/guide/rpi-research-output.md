---
type: guide
description: "Partly out of date, open the note: The researcher only maps (no design, no edits), backs every claim with file:line or a read quote, and writes RESEARCH.md in six sections."
sources: [{ resource: "90037db:.claude/agents/researcher.md#L7-L45" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The map-only research technique stands, but there is no longer an RPI pipeline with a planner that runs next and reads docs/rpi/RESEARCH.md (.claude/ holds only settings.json); the state of the work now lives in the branch and the pull request description (AGENTS.md).

Build the factual base a planner needs, nothing more. Stay read-only. No speculation presented as fact.

1. Before reading source, check the relevant `docs/specs/SPEC-NN-*.md`, `docs/reference/`, `docs/roadmap.md` and `CODING_STANDARDS.md`. For "why was this done this way", consult `docs/_archive/` (frozen SDD history), read-only.
2. Note the layers touched (`net` → `reduction` → `partition` → `merge` → `protocol` → coordinator/worker) and the SPEC-01 T/D/I/G invariants in play.
3. Analyse internal callers, external crates, covering tests and concrete risks (invariant breakage, `reduce_all ≅ run_grid`, the 690-test floor).
4. Overwrite `docs/rpi/RESEARCH.md`, dense enough that the planner need not re-research:
   - **Goal**: the task as understood.
   - **Impacted files**: likely changes or needed context, one-line why each.
   - **Symbols & logic**: key functions, types, flows, with `file:line`.
   - **Dependencies**: internal call sites and external crates.
   - **Tests in scope**: existing tests and invariants at risk.
   - **Findings & risks**: edge cases, gotchas, surprises.
5. State that Research is complete and the planner runs next in a fresh context.
