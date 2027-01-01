---
type: rule
description: "Partly out of date, open the note: Every behavioral change is red → green → refactor; a PR adding behavior without a test that would have failed before it is not ready."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L57-L85" }, { resource: "90037db:CONTRIBUTING.md#L53-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** TDD is still required (`CONTRIBUTING.md`), but the `beck-tdd-pattern-family` skill the note tells the reader to use is no longer in the tree, since `.claude/` holds only `.claude/settings.json`.

Write the failing test that pins the behavior, write the minimum code to pass it, then refactor with the test green. Reviewers look for the test-first evidence.

Why: the project's claim is correctness (the reduction engine and G1). As contributors add encoders, strategies and transports, TDD keeps the claim true.

For technique (Fake It, Triangulate, Obvious Implementation, Baby Steps, Test List) use the `beck-tdd-pattern-family` skill. Tiers and test placement: `docs/TESTING.md`.
