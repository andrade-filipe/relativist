---
type: fact
description: "`AGENTS.md` is the one page for every agent, and `CLAUDE.md` only imports it. `.claude/` holds only `settings.json`: the agents, the skills, the RPI pipeline and the audit pack left the tree, and git keeps them at `90037db`."
sources: [{ resource: "AGENTS.md" }, { resource: "CLAUDE.md" }, { resource: ".claude/settings.json" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:44:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- To list the old files: `git ls-tree -r --name-only 90037db .claude`. To read one: `git show 90037db:.claude/agents/planner.md`.
- What was found worth keeping in them went into these notes.
- Work passes from one session to the next through the branch and the description of the pull request, not through files in `docs/rpi/`.
- The commands to build and test are in `AGENTS.md`, under "The check".
- A change to `AGENTS.md`, `CLAUDE.md` or `.claude/` needs the approval of the maintainer (`.github/CODEOWNERS`).
