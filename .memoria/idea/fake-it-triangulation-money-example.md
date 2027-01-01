---
type: idea
description: "Worked cycle: fake `$5 + 10 CHF == $10`, triangulate with `$10 + 20 CHF == $20`, extract the rate lookup, and stop to design the missing-rate case."
serve_quando: ["My test passes with a hard-coded value and I want to see how to force the general code."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L100-L129" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Task: a `Money` value object adds only the same currency; add cross-currency addition.

Test list, written before any code:

1. `$5 + $5 == $10` (same currency, regression, already passing)
2. `$5 + 10 CHF == ?` (mixed currency needs an exchange-rate context)
3. With rate `$1 = 2 CHF`, `$5 + 10 CHF == $10`
4. Identity rate (`$1 = $1`); identity addition unchanged
5. Rate missing → explicit failure mode

- **Cycle 1** (One Step Test: confident, teaches the rate path): `assertEquals(Money.dollar(10), $5.plus(10 CHF, bank with rate))` fails because `plus` rejects cross-currency. Fake It: if the currency differs, `return Money.dollar(10)`. The hard-code is visible in the diff and will not survive Triangulation. No refactor yet: the code is too ugly to refactor, so ride the next cycle.
- **Cycle 2** (Triangulation): `$10 + 20 CHF` → `$20` fails against the literal. Use `this.amount + (other.amount / rate)`. On green, Extract Method: move the rate lookup into the bank object.
- **Cycle 3** (list item 5): exception, Result type or default rate is a design question upstream of TDD. Settle it (`design-first-discipline`), then red-green-refactor.
