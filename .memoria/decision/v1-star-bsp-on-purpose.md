---
type: decision
description: "Partly out of date, open the note: v1 is deliberately one coordinator, K static workers, star topology and BSP, because the research question is correctness, not grid infrastructure."
sources: [{ resource: "90037db:docs/roadmap.md#L12-L47" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The project's current state is in `docs/current-phase.md` (`AGENTS.md`), `next-steps.md` is now the contributor map at `docs/reference/next-steps.md`, and `progress.md` is archived history at `docs/_archive/progress.md`.

v1 is the minimum architecture that validates the TCC hypothesis: a single coordinator with K static workers in a star, Bulk Synchronous Parallel with barrier sync. Features explicitly excluded from v1 are in SPEC-13 R49-R50.

Roadmap documents: `next-steps.md` holds active status, priorities and milestones; `progress.md` the shipped-bundle history; `docs/roadmap.md` the architectural rationale (shipped items condensed). Tags: DONE (D-NNN / SPEC-NN; shipped and verified, artefacts in `docs/{qa,reviews,spec-reviews}/archive/`), PARTIAL (follow-ups deferred), ARCHIVED (dropped or superseded), no tag (pending).
