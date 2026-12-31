---
type: rule
description: "Partly out of date, open the note: A doc that explains a code module or subcommand is listed in `docs/architecture/modules.md` as well as in both the category table and by-module index of `docs/README.md`."
sources: [{ resource: "90037db:.claude/agents/doc-catalog.md#L7-L50" }, { resource: "90037db:.claude/skills/doc-curator/SKILL.md#L1-L16,L17-L87" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The sync rule's `doc-catalog` agent check no longer exists, since `.claude/` holds only `settings.json` (`.claude/settings.json`).

- Add or update the doc's row in `docs/README.md`: category table and by-module index.
- If it explains a module or subcommand, update `docs/architecture/modules.md`.
- Every module and subcommand in that map resolves, and code-explaining docs are reachable from it.

Check: the `doc-catalog` agent (catalog and module map completeness).
