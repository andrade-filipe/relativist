---
type: rule
description: "The implementer follows PLAN.md and edits only what it calls for, stops and reports if it is wrong, obeys the code standards, works test-first, pastes gate output, and commits only when the plan or user says."
sources: [{ resource: "90037db:.claude/agents/implementer.md#L7-L44" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
status: deprecated
superseded_by: "../rule/work-alone-until-merged.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no implementer agent, PLAN.md phase or wait for permission to commit; the agent works alone on a branch until the change is merged, with ./check.sh as the judge (AGENTS.md).

- Apply `docs/rpi/PLAN.md` steps in order. If the plan is wrong or incomplete, stop and report: a flawed plan goes back to the planner in a fresh context, never patched ad hoc or replaced by another architecture.
- Edit only what the plan calls for, with surgical changes that match the surrounding style.
- Obey `CODING_STANDARDS.md` ([rust-code-standards](../rule/rust-code-standards.md)): no `unwrap()`/`panic!` in production, no `unsafe` without `// SAFETY:`, `tracing` not `println!`, `thiserror` errors, newtype IDs, and the inviolable layer dependency direction.
- TDD per behavioural step: failing test, minimum code, refactor. Use the `beck-tdd-pattern-family` skill (Fake It, Triangulate, Obvious Implementation, Baby Steps, Test List). Core engine, distribution and invariant tests are library unit tests (tiers in `docs/TESTING.md`).
- Not done until green. Run and paste `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --lib` (required gate; `cargo test` when the change warrants), plus the plan's invariant re-checks such as `reduce_all ≅ run_grid`. The 690 v1 floor holds; the develop baseline does not regress.
- No commit unless the plan or user explicitly says so.
- Finish with files changed, verification output and anything the plan did not anticipate; then update docs.
