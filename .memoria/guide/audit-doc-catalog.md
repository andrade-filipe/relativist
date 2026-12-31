---
type: guide
description: "Partly out of date, open the note: The `doc-catalog` agent validates first (frontmatter, catalog, module map, links, drift), edits only catalog, frontmatter and `modules.md`, and ends with `catalog: OK` or `catalog: N issues`."
sources: [{ resource: "90037db:.claude/agents/doc-catalog.md#L1-L6,L7-L50" }, { resource: "90037db:.claude/skills/doc-curator/SKILL.md#L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `doc-catalog` agent, the `doc-curator` skill and the RPI step are gone from `.claude/` (only .claude/settings.json remains); the tree has a `cargo xtask kb catalog` command (xtask/README.md), and docs/README.md says to update the catalog and frontmatter when a doc is added or moved.

Run `.claude/agents/doc-catalog.md` (tools: Glob, Grep, Read, Edit, Write, Bash) after doc changes or in the RPI "update docs" step. The standard it enforces is `.claude/skills/doc-curator/SKILL.md`.

1. Enumerate live docs with Glob: every `*.md` under `docs/` except `_archive/**`, `specs/**` and `superpowers/**`. Read frontmatter with Read/Grep.
2. Check frontmatter, catalog completeness, module map and intra-repo links. For links, compute each target relative to its file and test that it exists (a short Bash loop is fine).
3. Drift, best-effort: grep `relativist-*/src` for flag and type names cited in reference docs; flag obvious staleness.
4. Report PASS/FAIL per check, with the offending `file:line` and a one-line fix.
5. Fix only when asked to "regenerate": add missing rows to `docs/README.md`, remove dead ones. Edit only the catalog, frontmatter blocks and `docs/architecture/modules.md`, never doc bodies or `docs/_archive/**`.
