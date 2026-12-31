---
type: rule
description: "Partly out of date, open the note: After a change (step 4 of RPI), updating the specs, reference pages and ROADMAP as needed is mandatory: follow doc-curator, keep catalog and module map in sync, validate with doc-catalog."
sources: [{ resource: "90037db:.claude/agents/README.md#L1-L60,L61-L81" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Correcting the documents a change makes wrong still applies, but there is no RPI step, doc-curator skill or doc-catalog agent, and docs/README.md is where to find them (AGENTS.md).

Update the living docs for anything that changed (a spec invariant, a reference page, the ROADMAP) before starting the next task. This is not optional. Docs are catalogued for fast LLM retrieval, and stale docs poison the next Research phase.

It was written as step 4 of the RPI cycle; RPI was the mandatory way of working until 2026-12 and is no longer mandatory.

- `doc-curator` skill (`.claude/skills/doc-curator/SKILL.md`): frontmatter schema (keywords, summary, modules, specs), compactness rules, and keeping the catalog `docs/README.md` and the module map `docs/architecture/modules.md` in sync.
- `doc-catalog` agent (`.claude/agents/doc-catalog.md`): validates that every live doc has frontmatter, is in the catalog and has no broken links; regenerates the catalog on request.
