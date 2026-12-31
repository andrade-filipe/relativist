---
type: idea
description: "Ten minutes red means the step was too big: shrink it with Baby Steps or a Child Test instead of dropping the safety net or reaching for the debugger."
serve_quando: ["My test has been failing for a long time, or I don't know which test to write next."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L51-L70,L130-L151" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Baby Steps:** size each cycle to close in minutes. Steps can be large in familiar territory and should be tiny (one line of test, one of production) in unfamiliar code, a tricky algorithm or a flaky environment. If you cannot see the green bar, the step is too big.
- **One Step Test:** from the test list, pick one you are confident you can pass, that teaches you something new and moves the system one observable behavior closer to done. Not the hardest, the most thorough or the highest-coverage test. Knowledge should increase monotonically.
- **Child Test:** when a test is too big to pass directly, write a smaller one inside the same intent. Passing it brings the parent closer. Apply recursively.

Using the debugger before shrinking the step is the anti-pattern.
