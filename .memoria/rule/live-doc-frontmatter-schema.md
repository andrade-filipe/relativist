---
type: rule
description: "Partly out of date, open the note: Every live narrative doc starts with YAML frontmatter (`title`, `summary` ≤140 chars, `keywords`, `modules`, `specs`, `audience`, `status`, `updated`), with no required field missing or empty."
sources: [{ resource: "90037db:.claude/agents/doc-catalog.md#L1-L6,L7-L50" }, { resource: "90037db:.claude/skills/doc-curator/SKILL.md#L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `doc-catalog` agent and `doc-curator` skill are gone; the remaining tool, `cargo xtask kb catalog`, requires only `title` and `summary` (`xtask/README.md`), while `docs/README.md` still lists the frontmatter fields.

```yaml
---
title: <short human title>
summary: <one sentence, <=140 chars: what this doc is>
keywords: [<8-15 lowercase terms a searcher would grep for>]
modules: [<code modules explained, e.g. net, merge; [] if none>]
specs: [<related SPEC-NN ids; [] if none>]
audience: [<subset of: user, contributor, llm, researcher>]
status: <reference | guide | draft>
updated: <YYYY-MM-DD>
---
```

- `keywords` is load-bearing: the catalog and `grep` find the doc by it. Include terms, synonyms, flag names, type names and SPEC ids.
- `summary` is specific (names the phase, feature or topic), not generic.
- Never invent `summary` or `keywords`: derive them from the doc body, or flag for the author.
- Exempt: `docs/specs/**` (catalogued in `docs/specs/README.md`; a new spec updates that file) and `docs/_archive/**`. The `doc-catalog` agent also excludes `docs/superpowers/**` (dated design records); the `doc-curator` text does not.

Check: the `doc-catalog` agent flags any missing or empty required field.
