---
type: fact
description: "The core's \"no I/O\" rule does not mention clocks, yet `merge/grid.rs` reads the clock 15 times for metrics; either write the exception into the rule or move the clock out of the core."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The core reads the clock 15 times in `merge/grid.rs`, for metrics. The CodeRabbit instructions (#78) accept a clock that only feeds metrics. The rule itself is silent (found 2026-12-24): write the exception there, or move the clock out of the core.
