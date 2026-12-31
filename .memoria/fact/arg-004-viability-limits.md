---
type: fact
description: "ARG-004: distributed reduction is always correct but efficient only under certain workload conditions (Profiles A, B target, C slowdown)."
sources: [{ resource: "90037db:docs/theory-bridge.md#L45-L60" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:02Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

2026-03-25. Moderate (sub-arguments range Strong to Weak; see its internal table).

- Premises: V1 correctness from ARG-001–003; V2 overhead decomposable by phase; V3 O(N²) `findRedexes` is an implementation artifact; V4 Haskell prototype data; V5 six shared→distributed dimensions; V6 no-fault scope; profile conditions A/B/C.
- Thesis: viable and efficient under identifiable conditions (per-round local/overhead ratio, round count, border fraction), not universally advantageous. Correctness is unconditional; efficiency is workload-shaped.
- Profiles: A embarrassingly parallel; B expansion+collapse (real target); C sequential dependency (slowdown).
- Dependents: SPEC-14 benchmark scenarios; ROADMAP §2.40, cited in `docs/theory-bridge.md` as "break-even c_o/c_r = 2.2". The limitations doc (`docs/benchmarks/limitations.md:20`) instead calls 2.2 the observed ratio, with < 0.50 needed for w=2.
- Basis: DISC-006 v2, DISC-007 v2, DISC-008 v2.
- Source, in the thesis repo: `discussoes/argumentos/ARG-004-viabilidade-limites-praticos.md`.
