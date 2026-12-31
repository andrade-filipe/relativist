---
type: guide
description: "Partly out of date, open the note: A Claude Code PreToolUse hook on Bash (block-dangerous-git.sh, not included in this repository) stops push, reset --hard, clean -f, branch -D and checkout/restore . by exiting with code 2."
serve_quando: ["the agent ran a force push or reset --hard and I want it blocked before it executes"]
sources: [{ resource: "90037db:.claude/skills/pocock-git-guardrails/SKILL.md#L11-L113" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `.claude/skills/pocock-git-guardrails/` folder the note describes as present, with its `composition.yaml`, is gone, and `.claude/` holds only `settings.json`, whose deny list blocks `git push --force`, `gh pr merge --admin` and `cargo publish` without a hook (.claude/settings.json).

Blocked: `git push` (every variant, including `--force`), `git reset --hard`, `git clean -f` / `git clean -fd`, `git branch -D`, `git checkout .`, `git restore .`. The agent gets a message saying it has no authority to run them.

1. Ask the scope: this project (`.claude/settings.json`) or all projects (`~/.claude/settings.json`).
2. Put `block-dangerous-git.sh` in `.claude/hooks/` or `~/.claude/hooks/`, then `chmod +x`. The skill says to copy it from its own `scripts/block-dangerous-git.sh`, but that file is missing from this repository (`.claude/skills/pocock-git-guardrails/` has no `scripts/` folder): get it from the original, https://github.com/mattpocock/skills/tree/main/skills/misc/git-guardrails-claude-code, or write it to the contract in step 5.
3. Add under `hooks.PreToolUse`, merging into the existing array without overwriting other settings:
   ```json
   {"matcher": "Bash", "hooks": [{"type": "command", "command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/block-dangerous-git.sh"}]}
   ```
   For global scope the command is `~/.claude/hooks/block-dangerous-git.sh`.
4. Ask whether to add or remove patterns, and edit the copied script.
5. Test by hand: `echo '{"tool_input":{"command":"git push origin main"}}' | <path-to-script>` must exit 2 and print BLOCKED to stderr. With exit 0 or 1 the hook may not block.

Pitfalls:
- It does not check for conflicting hooks; review by hand if a `PreToolUse` hook with another matcher or an overlapping command exists.
- It is bash; where the Bash tool runs on PowerShell, a PowerShell variant may be needed.
- The list (Pocock's original design) is not exhaustive (e.g. `git tag -d` and some rebase modes pass).

Provenance is in the skill's `composition.yaml`; its compliance badges (`badges-draft.yaml`) are pending architect sign-off.
