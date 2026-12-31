---
type: rule
description: "Partly out of date, open the note: Intra-repo Markdown links in live docs must resolve to existing files, and catalog rows must not point to missing ones; `_archive/` links are left as they are."
sources: [{ resource: "90037db:.claude/agents/doc-catalog.md#L1-L6,L7-L50" }, { resource: "90037db:.claude/skills/doc-curator/SKILL.md#L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The link rule's `doc-catalog` agent check no longer exists, since `.claude/` holds only `settings.json` (`.claude/settings.json`).

- Resolve each link relative to its own file; flag links into moved or removed paths.
- When moving or renaming a doc, fix inbound links.
- Do not check or edit `docs/_archive/**`: its links intentionally reflect old layouts.
- Every live doc is in `docs/README.md`, and no catalog row points to a file that no longer exists.

Check: the `doc-catalog` agent (link integrity and catalog completeness).
