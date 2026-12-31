---
type: guide
description: "Partly out of date, open the note: Because a task carries the harness of its old base commit, write task copies containing the variant; the baseline is a variant too, applied to every task."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L189-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** What tells an agent how to work is now `AGENTS.md`, which `CLAUDE.md` only imports, and the old agents, skills and pipeline are gone from `.claude/`, so a baseline list without `AGENTS.md` misses the harness (AGENTS.md, CLAUDE.md, docs/current-phase.md).

Why: otherwise a W3 change reaches no task, and tasks could run under different harnesses.

- A variant = a list of paths, their source commit, and paths to remove (P1 and P3 delete files).
- A tool writes a copy of each task already containing the variant, so no Harbor overlay feature is needed.
- Baseline = the `develop` harness at a recorded commit, on every task.
- The baseline list holds only what tells an agent how to work: `CLAUDE.md`, `.claude/`, the ignore file, the two coding guides. Docs stay as each task has them; a report lists names that then lead nowhere.
- When a package changes docs (P3), both arms of its gate list those docs from the same base commit (before the package in one, after in the other), and both pass the leak check.
- A missing path or commit stops the campaign. Each run records variant name and commit.

Done when the private test suite passes cases for add, replace, remove, missing path, seeded leak (caught) and empty scan (fails), with no model run, and a second agent applies two variants to one task and compares the trees.
