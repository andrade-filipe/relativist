---
type: guide
description: "Package P3 repoints agent files from docs/specs and docs/_archive to docs/kb, and its eval arm removes both folders but cannot measure the old code comments."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L414-L451" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The agent files and skills this package repoints (`researcher`, `doc-catalog`, `doc-curator`) are gone from `.claude/`, and `AGENTS.md`, the one page for every agent, already points to `docs/kb/` and to the notes in `.memoria/` (.claude/settings.json, AGENTS.md).

- Point `researcher`, `doc-catalog`, `doc-curator`, `CLAUDE.md` and `AGENTS.md` at `docs/kb/`.
- `docs/README.md` gets the generated catalog, with the KB and the ADRs. Live docs keep their fields and gain `id`, `type`, `diataxis`, `see_also`. Settle `modules`: nodes use paths, live docs used module names.
- The variant removes `docs/specs/` and `docs/_archive/`, so the gate measures the docs as Task 24 leaves them. It does **not** measure the code comments: Task 23 rewrites them later, so in the P3 arm 1,634 lines still cite removed specs. The report says so.
- Until Task 23 those ids must still resolve. Nodes list them in `aliases` as `SPEC-02/R6`, while comments may write `SPEC-02 R6`: tell `researcher` to search `docs/kb/` for the first form. `dropped` items and a bare `SPEC-19` have no alias.

Ready when all three hold:
- `cargo xtask kb catalog --check` exits 0;
- `grep -l 'docs/kb' AGENTS.md .claude/agents/researcher.md .claude/agents/doc-catalog.md .claude/skills/doc-curator/SKILL.md` prints all 4 names, and `CLAUDE.md` imports the first;
- `grep -rnE 'docs/specs|_archive' CLAUDE.md AGENTS.md .claude docs/README.md` prints nothing (alone it proves only absence).
