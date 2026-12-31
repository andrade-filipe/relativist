---
type: rule
description: "A change that can affect an invariant (T1-T7, D1-D6, I1-I5, G1) must name it and keep its verifying tests green."
sources: [{ resource: "90037db:docs/theory/invariants.md#L12-L77" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:16Z" }
---
Preserve these at every step. If a change can affect one, keep the tests that verify it green and name the invariant in the change. Formal definitions and proofs: `docs/specs/SPEC-01-invariantes.md`; working summary: `docs/theory/invariants.md`.

- **Theory** (from Lafont; if one breaks, the model is wrong, not just the code): T1 port linearity; T2 interaction only principal-to-principal (port 0); T3 distinct active pairs share no agent; T4 strong confluence; T5 the six rules have exactly Lafont's topologies; T6 unique normal form of terminating nets; T7 interaction count is order-independent.
- **Distribution:** D1 `merge(split(net)) ≅ net`; D2 isomorphism under partitioning, modulo AgentId renaming; D3 border wires tracked; D4 disjoint AgentId range per partition (extended for free-list reuse); D5 free ports and boundary markers survive split/merge; D6 result independent of worker count and order.
- **Implementation:** I1 bidirectional port array; I2 every `PortRef` points to a live agent or valid free port; I3′ unique AgentIds (relaxed for free-list slot reuse); I4 reduction prunes stale redex-queue entries; I5 create/remove/connect/disconnect keep I1–I4.
- **G1:** `reduce_all(net) ≅ extract_result(run_grid(net, K))` for every terminating net and every K. It holds because T4 holds and the D layer preserves structure. By default the benchmark suite checks distributed output against sequential on every repetition, through each benchmark's `verify()`. Most use `nets_isomorphic`; those that reduce to nothing check that both nets are empty, and `church_sum_of_squares` accepts equal decoded values first and falls back to isomorphism.
- **Exception, `--skip-g1`:** the suite uses `nets_match_counts` instead (`relativist-core/src/bench/suite.rs:518`), a symbol-count check that is necessary but not sufficient for isomorphism. It exists because full isomorphism becomes intractable above ~5000 non-empty agents. A pass is only "G1 weak". The flag's help in `config.rs` says the CSV marks such results "G1 weak", but the CSV writer only emits the ordinary `correct` column, so record the use of the flag yourself.
