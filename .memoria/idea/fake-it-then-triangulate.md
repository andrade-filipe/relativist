---
type: idea
description: "Unsure of the code: return the expected literal (Fake It), then write a second test that only general code can pass; write the real code directly only when certain."
serve_quando: ["I know what behavior I want but not yet how to code it, or I hard-coded a value to pass."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L27-L50" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The atomic unit is one closed red-green-refactor loop. The next test does not start until it closes, and if it cannot close in minutes, the step was too big.

- **Red:** a small test names the next required behavior. It must fail in the specific way you predicted. An unexpected failure means your model of the code is wrong, so investigate before writing production code.
- **Green:** write the minimum code. Ugly is allowed: hard-coded literals, copy-paste, dead branches. The goal is the green bar, not the right code.
- **Refactor:** on green, improve the design with named Fowler refactorings. No new behavior, no new tests, all tests stay green.

Moves for Green, chosen by how uncertain you are:

- **Fake It** (safe default): return a literal taken from the test's expected value, e.g. `return Money.dollar(10)` for `$5 * 2 == $10`. It is transitory.
- **Triangulation** (obligatory after Fake It, or after over-fitting to one example): a second test from a different angle, e.g. `$5 * 3 == $15`, forces `amount * multiplier`. Without it the hard-code ships.
- **Obvious Implementation** (only at zero uncertainty): the code is small and known, e.g. `return a + b`. A wrong call puts you back on red without the cushion of a smaller step, so when in doubt, Fake It.

The source groups Beck's patterns into five families shipped as one skill, because Beck's book co-cites them tightly and splitting them would multiply co-dependencies for no conceptual gain.
