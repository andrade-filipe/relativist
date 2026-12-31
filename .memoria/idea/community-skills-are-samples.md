---
type: idea
description: "A popular community skill shows community fit, not project fit: borrow its shape, never copy it verbatim or auto-install it."
serve_quando: ["'can I just install this community skill the agent found?'"]
sources: [{ resource: "90037db:.claude/skills/npx-skillfish-search/SKILL.md#L26-L40" }, { resource: "90037db:.claude/skills/npx-skills-search/SKILL.md#L31-L45" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:54Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- High stars or install counts do not override the framework's `framework-glossary`, `techniques-glossary`, `workflows-glossary` and tier system.
- Never install, remove, update, sync or submit without confirmation: these change global or project state, and `submit` changes a public registry.
- Extract the shape or idea (description density, trigger categories, body layout) and author to local conventions: tier-aware frontmatter, REF citations, anti-triggers, write-boundary discipline.
- Sampling is not a write route. The two search skills (2026-06-26) say it does not bypass an architect-only `.claude/skills/*` write boundary declared in `CLAUDE.md`: the `architect` meta-agent writes `.claude/skills/<name>/SKILL.md` under a `goal-execution` envelope, never `general-purpose` or the search skill. That boundary is not in place in this repository: its `CLAUDE.md` does not declare it and `.claude/agents/` has no `architect`.

Companion skills: `superpowers:writing-skills` (the authoring loop, fed by these samples), `framework-glossary` (tier → `artifact_type=skill` mapping), `ref-index` (REF citations for the new skill's evidence section, if applicable).

Pointers: https://skills.sh, `npx skills --help` (per subcommand: `npx skills <subcommand> --help`), auto-memory `[[reference-npx-skills-catalog]]` and `[[feedback-dispatch-via-repo-subagents]]`.
