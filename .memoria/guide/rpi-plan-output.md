---
type: guide
description: "Partly out of date, open the note: The planner trusts RESEARCH.md, designs the smallest correct change with a failing test first per behavioural step, and writes PLAN.md with verification and rollback."
sources: [{ resource: "90037db:.claude/agents/planner.md#L7-L47" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The planning technique stands, but the RPI pipeline and its fresh-context implementer are gone (.claude/ holds only settings.json), and a change is now verified with `./check.sh` rather than a hand-picked list of cargo commands (AGENTS.md, check.sh).

Read-only; no production code.

- Trust `docs/rpi/RESEARCH.md`; re-read source only for a concrete gap it left open.
- Make the minimal edits that keep the layer direction and SPEC-01 invariants; extend existing patterns rather than invent.
- Order each behavioural step as failing test → code → refactor, naming the test and where it lives (library unit test for core, engine or invariant behaviour, so `cargo test --lib` runs it; `docs/TESTING.md`).

Overwrite `docs/rpi/PLAN.md`, dense and unambiguous since it is followed literally:

1. **Context**: goal and load-bearing findings (`file:line`).
2. **Implementation steps**: numbered, atomic, ordered; each names file and change and is verifiable alone.
3. **Files to modify**: exact paths.
4. **Verification strategy**: exact commands (`cargo test …`, `cargo clippy --all-features -- -D warnings`, `cargo fmt --check`), new or extended tests, and how `reduce_all(net) ≅ run_grid(net, n)` is re-checked when distribution can be affected. The 690 v1 floor holds; the v2 baseline does not regress.
5. **Rollback**: how to back out a failed step.

Then state that the plan is ready and the implementer runs next in a fresh context.
