---
type: rule
description: "Partly out of date, open the note: TDD is mandatory (failing test first), and core, engine or invariant behaviour is tested by a library unit test."
sources: [{ resource: "90037db:CLAUDE.md#L59-L112,L113-L121" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The beck-tdd-pattern-family skill is gone, and the library tests are run by ./check.sh (check.sh, AGENTS.md).

Write the failing test first. Core, engine and invariant behaviour goes in a library unit test (the `cargo test --lib` gate). `CONTRIBUTING.md` makes TDD mandatory; the skill `.claude/skills/beck-tdd-pattern-family` supports it.
