---
type: rule
description: "Partly out of date, open the note: Write docs for retrieval: one canonical home per topic, link instead of copying, grep-able headings with stable kebab-case anchors, English, present tense, active voice."
sources: [{ resource: "90037db:.claude/skills/doc-curator/SKILL.md#L1-L16,L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The style guidance stands, but there is no RPI "update the living docs" step any more; `AGENTS.md` just says to correct the documents your change makes wrong.

The aim is to give an LLM or a human exactly the right context, fast; retrieval beats prose volume.

- **Compact:** say it once, in the fewest words that stay precise; cut filler and restated context.
- **No redundancy:** if two docs cover the same thing, merge them or point one to the other. Theory goes in `docs/theory/`, architecture in `docs/architecture/`, formal detail in `docs/specs/`.
- **Keyword-first:** lead sections with the term a reader greps for, in a heading.
- **Stable anchors:** predictable kebab-case `##`/`###` headings and filenames; do not rename headings casually.
- **Tables** for enumerable facts (flags, modules, rules).
- **Verify** claims against the code before writing them; no stale flags, paths or counts. Never cite `docs/_archive/` as current behaviour.

This applies on any add, move, rewrite or review under `docs/`, and in the RPI "update the living docs" step after a behaviour change. Formal specs keep their own format.
