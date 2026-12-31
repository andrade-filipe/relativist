---
type: idea
description: "Partly out of date, open the note: Before designing a SKILL.md, sample community shapes from skill.fish with `npx skillfish search <term> --json`, and from skills.sh too, because the two catalogs differ."
serve_quando: ["I am about to write or review a skill and don't want to design it in a vacuum, I want to know whether a community skill already exists for a domain, or I need to reproduce the installed skills on another machine."]
sources: [{ resource: "90037db:.claude/skills/npx-skillfish-search/SKILL.md#L1-L5,L41-L48" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
---
**Since the switch to `AGENTS.md`:** The sampling technique stands, but the tree has no `.claude/skills/` or repo agents and skills to follow the note's architect-only write rule with; `.claude/` holds only `settings.json`, and changes under it need the maintainer's approval (`.github/CODEOWNERS`).

- **Registry:** https://skill.fish, queried by the `npx skillfish` CLI. It parallels skills.sh (`npx skills` CLI, skill `npx-skills-search`). Their catalogs overlap but are not identical, so sample both when coverage matters.
- **When:** while the skill is being shaped, not after it is written. Run it before `superpowers:writing-skills` and feed that loop the samples. Designing a new Technique-tier skill (`technique → .claude/skills/<technique>/SKILL.md`) is one trigger, alongside drafting or reviewing any `.claude/skills/<name>/SKILL.md`.
- **What to sample:** description style, trigger density, frontmatter, `marketplace_metadata`, owner/repo and star counts.
- **Discovery without installing:** non-interactive `search` is the cheapest channel; `--json` for automation.
- **Restore a skill set:** `bundle` → `skillfish.json` → `install`. Unique to skillfish; `npx skills` has no analogue.
- **Commands:** `add | remove | update | list | install | bundle | submit | init`. Always confirm with the user before `add`, `remove`, `update`, `install` or `submit`: they change global or project state, and `submit` changes the public registry.
- **All flags:** `npx skillfish --help` and `npx skillfish <subcommand> --help`; global `--json` is documented in the top-level help.
- **Use something else for:** skills.sh or the `skills` CLI (`npx-skills-search`); REF-NNNN lookups (`ref-index`); tier classification (`framework-glossary`, which holds the tier → artifact_type=skill mapping); a new repo-internal skill needing no sampling (`superpowers:writing-skills` directly); MCP server discovery (`smithery-ai-cli`).
- **Writing the result:** the sample shows what the community does; the framework glossaries and the architect's write boundary decide what to do with it. `.claude/skills/*` is architect-only to write (`[[feedback-dispatch-via-repo-subagents]]`); never use `general-purpose` to write a skill. Cite REFs through `ref-index` in the new skill's evidence section if applicable.
