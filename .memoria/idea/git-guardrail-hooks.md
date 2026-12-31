---
type: idea
description: "Partly out of date, open the note: The pocock-git-guardrails skill describes Claude Code PreToolUse hooks that block listed dangerous git operations before they run; it covers git only, and its hook script is missing from this repository."
serve_quando: ["an agent will run git unattended and I fear a push, a force push, reset --hard or deletion of a frozen branch."]
sources: [{ resource: "90037db:.claude/skills/pocock-git-guardrails/SKILL.md#L1-L10" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `.claude/skills/pocock-git-guardrails/` folder is no longer in the tree, and `.claude/settings.json` now denies `git push --force`, `gh pr merge --admin` and `cargo publish` through permission rules.

`.claude/skills/pocock-git-guardrails/` describes how to block destructive commands such as force push, `reset --hard`, branch deletion and `clean`. It also triggers on "add git guardrails", "prevent git push" (plain push), "block dangerous git ops" or "protect my repo from Claude".

Steps: choose project or global scope, copy the hook script, wire it into the matching `settings.json`, optionally customize the blocked patterns, and verify that the hook fires.

The skill calls the script bundled (`scripts/block-dangerous-git.sh`), but this repository does not have it: the skill's folder has no `scripts/`. Get it from the original below, or write it, before the copy step.

Only git operations in the blocked list are covered: unlisted git operations and non-git shell commands are not blocked.

By Matt Pocock, MIT license: https://github.com/mattpocock/skills/tree/main/skills/misc/git-guardrails-claude-code
