---
type: guide
description: "Partly out of date, open the note: Before writing a skill, sample 3–5 skill.fish examples; to pin or copy an installed set, bundle, dry-run the install, then apply."
serve_quando: ["'I am about to write a new agent skill and want to see how others shaped theirs'"]
sources: [{ resource: "90037db:.claude/skills/npx-skillfish-search/SKILL.md#L26-L40" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The sampling and restore steps stand, but there is no architect write boundary to author a skill under (.claude/ holds only settings.json), and a change under .claude/ now needs the maintainer's approval (.github/CODEOWNERS, docs/MAINTAINER-GITHUB-SETUP.md §4.3).

- **Before authoring** `.claude/skills/<new-name>/SKILL.md`: run `npx skillfish search <closest-keyword> --limit 5 --json`, read 3–5 SKILL.md files from the returned `github` URLs for description density and trigger-list shape, then write with `superpowers:writing-skills` or directly under the architect write boundary. Also run `npx skills find <term>` to cover both registries.
- **Vague ask** ("a skill for postgres migrations?"): run `npx skillfish search <term> --limit 10`, show the top hits with stars and URLs, and let the user choose to install or inspect. If skill.fish was not named, run `npx skills find` too.
- **Restore or pin:** to reproduce the installed skills on another machine or pin a known-good set, run `npx skillfish bundle --project` (or `--global`). On the target, run `npx skillfish install --project --dry-run`, then `npx skillfish install --project -y`. This declarative loop has no direct `npx skills` equivalent; the closest are `experimental_sync` / `experimental_install`.

Never run `npx skillfish add`, `remove`, `update`, `install` or `submit` without confirmation.
