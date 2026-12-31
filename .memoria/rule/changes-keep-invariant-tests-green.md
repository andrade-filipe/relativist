---
type: rule
description: "Partly out of date, open the note: A change that can affect T1–T7, D1–D6, I1–I5 or G1 keeps their tests green and says which invariant it touches; specs are reference, not a per-change gate."
sources: [{ resource: "90037db:CONTRIBUTING.md#L115-L175" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** RPI is gone, the implementation invariants run I1–I7 (`docs/specs/SPEC-01-invariantes.md`), and the tests are run with `./check.sh`, never a whole `cargo test` on a developer machine (`AGENTS.md`).

The 28 specs in `docs/specs/` document the design. Under RPI they are reference, not a per-change gate, but remain the source of truth for the formal claims. Load-bearing invariants are in `docs/specs/SPEC-01-invariantes.md`:

- T1–T7: theoretical invariants from Interaction Combinator theory.
- D1–D6: distribution invariants for correct partitioned reduction.
- I1–I5: implementation invariants for data-structure correctness.
- G1, the fundamental property: `reduce_all(net) ≅ run_grid(net, n)`.

Any change that can affect these must keep the verifying tests green and should name the invariant it touches.

Check: the existing tests that verify the invariants, run by `cargo test`.
