---
type: fact
description: "Partly out of date, open the note: Start at docs/README.md (keyword catalog); 28 English specs in docs/specs, and reproduce_article/ data must not be modified."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `.claude/skills/doc-curator` and `.claude/agents/doc-catalog` entry points no longer exist, as `.claude/` holds only `settings.json` (.claude/settings.json).

- `docs/README.md`: master documentation catalog, keyword-searchable.
- `docs/specs/`: 28 formal specifications.
- `docs/roadmap.md`: v2+ features; break-even analysis in section 2.40.
- `docs/reference/next-steps.md`: what the software should do next, for contributors.
- `reproduce_article/`: frozen benchmark evidence and reproduction scripts. **Do not modify the data.**
- `docs/_archive/`: frozen SDD history, read-only.
- `.claude/skills/doc-curator` and `.claude/agents/doc-catalog`: keep docs LLM-grade.
- `CONTRIBUTING.md`, `CODING_STANDARDS.md`, `docs/TESTING.md`: workflow and gate, code rules, test tiers.
