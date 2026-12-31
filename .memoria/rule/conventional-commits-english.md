---
type: rule
description: "Partly out of date, open the note: Use Conventional Commits, one logical change per commit, checks green at each commit, specs and code always in English."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L57-L85" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There are no longer three checks to keep green: the single command `./check.sh` runs them all and must pass before a pull request is opened, while the three required checks on GitHub (`line / check`, `line / guard`, `line / review`) apply to the pull request (AGENTS.md, CONTRIBUTING.md).

- Prefixes: `feat:`, `fix:`, `refactor:`, `docs:`, `chore:`, `test:`.
- One logical change per commit; keep the three checks green at each commit.
- Specs and code are always written in English.
