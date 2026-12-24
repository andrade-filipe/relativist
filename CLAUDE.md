# CLAUDE.md — Relativist

The rules for every agent are in `AGENTS.md`. The next line loads that file; do not replace it with a sentence that points at it.

@AGENTS.md

## Only for Claude Code

- Work goes through three agents, each in a fresh context: `researcher` writes `docs/rpi/RESEARCH.md`, `planner` writes
  `docs/rpi/PLAN.md`, `implementer` edits the code and the tests. Only `implementer` writes code. The two files are disposable and
  gitignored. The full loop: [`.claude/agents/README.md`](.claude/agents/README.md).
- For tests, use the skill `beck-tdd-pattern-family`. For documentation, the skill `doc-curator` and the agent `doc-catalog`.
