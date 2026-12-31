---
id: decision/in-place-mutation
type: decision
title: Reduce by in-place mutation of the Net
aliases: [SPEC-03/R24]
modules: [relativist-core/src/reduction/]
verified_by: []
depends_on: [invariant/active-pairs]
status: current
---

**Context.** The prototype built a new immutable `Net` per step: O(agents + wires) allocation and GC pressure each time.

**Options.** Persistent/immutable nets versus mutating one `Net` (as HVM2 and HVM4 do).

**Outcome.** Mutate in place; per-step allocation is O(1) amortized (only commutation or erasure may grow a `Vec`). It is safe
because active pairs are disjoint ([[invariant/active-pairs]]): consuming one pair cannot corrupt another pending one. Any
design that needs snapshots (rollback, speculative reduction) must clone explicitly, since the engine will not.
