---
type: guide
description: "Partly out of date, open the note: `npx skillfish` searches the skill.fish registry and, unlike `npx skills`, snapshots installed skills to skillfish.json and restores them."
serve_quando: ["'is there a ready-made agent skill for this?' or 'how do I reproduce my installed skills on another machine?'"]
sources: [{ resource: "90037db:.claude/skills/npx-skillfish-search/SKILL.md#L6-L25" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
**Since the switch to `AGENTS.md`:** The CLI facts stand, but this tree has no architect agent for installs to go through (`.claude/` holds only `settings.json`); a project install that lands in `.claude/` needs the maintainer's approval as code owner to enter `develop` (.github/CODEOWNERS, docs/MAINTAINER-GITHUB-SETUP.md §4.3).

Sibling of `npx-skills-search` (skills.sh). The skill itself is read-mostly and edits no files; installs and writes go through the architect. `--json` is global (every subcommand), unlike `npx skills`, which attaches it to subcommands such as `list`.

- `npx skillfish search <query> [-l/--limit <n>]`: non-interactive, the primary sampling call; returns `name / slug / owner / github / url / description / stars`.
- `npx skillfish list [--project|--global|--agent <name>]`: installed skills across detected agents.
- `npx skillfish add <owner/repo> [skill-name]`: from a GitHub repo; `--global` (`~/.claude`), `--project` (`./.claude`), `--path <p>`, `--all`, `--force`, `-y/--yes`. `--path` or `owner/repo/plugin/skill` installs one skill from a multi-skill repo, which `npx skills add` does not expose directly.
- `npx skillfish remove [skill]`, `npx skillfish update`.
- `npx skillfish bundle [--global|--project]`: writes installed skills to `skillfish.json` (writes only the manifest). No `npx skills` equivalent.
- `npx skillfish install [--global|--project] [-y] [--dry-run]`: installs what `skillfish.json` lists.
- `npx skillfish submit <repo> [-y]`: publishes to the PUBLIC registry (no `npx skills` equivalent).
- `npx skillfish init [--name --description --author --version --license -y --project|--global]`: scaffolds a local skill.

Confirm with the user before `add`, `remove`, `update`, `install` (without `--dry-run`) or `submit`.
