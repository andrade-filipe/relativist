---
type: rule
description: "Partly out of date, open the note: Adding or moving a doc means updating `docs/README.md` and the doc's frontmatter; the `doc-catalog` agent validates that every live doc has frontmatter and is listed."
sources: [{ resource: "90037db:docs/README.md#L115-L140" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
**Since the switch to `AGENTS.md`:** Updating `docs/README.md` and the doc's frontmatter by hand still applies (`docs/README.md`), but the `doc-curator` skill and the `doc-catalog` agent are gone from `.claude/` and nothing in `./check.sh` validates the catalog; `cargo xtask kb catalog` exists (`xtask/README.md`), but `docs/README.md` does not have the marker lines it needs.

Add or move a doc: update `docs/README.md` and the doc's frontmatter. The writing standard is the `doc-curator` skill (`.claude/skills/doc-curator/SKILL.md`).

Check: the `doc-catalog` agent (`.claude/agents/doc-catalog.md`) validates that every live doc has frontmatter and appears in the catalog.
