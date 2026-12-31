---
type: guide
description: "`npx skills find <term>` searches skills.sh with install counts; anything that changes installed skills needs the user's confirmation first."
serve_quando: ["'does someone already publish a skill for this task, and how popular is it?'"]
sources: [{ resource: "90037db:.claude/skills/npx-skills-search/SKILL.md#L1-L5,L6-L30" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:54Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The skill is read-mostly: it never edits files itself. Its text (2026-06-26) sends any actual install or write through an `architect` agent, under an architect write boundary; this repository has no such agent in `.claude/agents/`, and its `CLAUDE.md` declares no such boundary.

- `npx skills find <term>`: non-interactive, returns `owner/repo@skill`, install count and URL; the cheapest discovery channel.
- `npx skills list [-g] [--json]`: installed skills (project by default, `-g` global).
- `npx skills add <owner/repo[@skill]>`: `-g`, `-a <agent>`, `-s <skill>` (target slot), `--all`, `--copy`.
- `npx skills remove [skills]`, `npx skills update [skills...]`, `npx skills init [name]` (scaffold).
- `npx skills experimental_sync` (sync local manifest with marketplace), `npx skills experimental_install` (bulk install).

Confirm before `add`, `remove`, `update` or `experimental_*`.

- **Before authoring:** use it while a `.claude/skills/<new-name>/SKILL.md` is being shaped, not after. Run `npx skills find <closest-keyword>` first, pull 3–5 examples (description style, triggers, frontmatter, `marketplace_metadata`), then use `superpowers:writing-skills` or author directly. This covers Technique-tier skills (`technique → .claude/skills/<technique>/SKILL.md`).
- **Vague ask** ("is there a skill for postgres migrations?", "what's on skills.sh for code review?"): run `npx skills find <term>`, show the top hits with install counts, and let the user decide whether to install or just inspect.
- **Install or uninstall request:** echo the exact `npx skills add|remove|update` command, confirm scope (`-g` or project) and get confirmation before running it.

Not for: REF-NNNN lookups (`ref-index`), tier classification (`framework-glossary`), authoring with no sampling (`superpowers:writing-skills`), MCP server discovery (`smithery-ai-cli`).
