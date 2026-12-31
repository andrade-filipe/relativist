---
type: fact
description: "`USAGE_GUIDE.md` is a moved-file stub, so \"§11.x\" citations are stale; §11.5 (full G1 overnight) is now in docs/benchmarks/limitations.md and the invariants are in docs/theory/invariants.md."
sources: [{ resource: "90037db:USAGE_GUIDE.md#L1-L12" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:38Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:23:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `USAGE_GUIDE.md` was split into `docs/`: `docs/guides/README.md` (numbered guides), `docs/reference/cli.md`, `docs/reference/troubleshooting.md`, `docs/benchmarks/README.md`.
- The stub links to `docs/reference/invariants.md` and `docs/INDEX.md`, which do not exist. Use `docs/theory/invariants.md` (G1/D3/D6) and the catalog `docs/README.md`.
- Code, specs and frozen evidence still cite old sections:
  - §11.3: Phase 3 LAN (see `docs/benchmarks/phase-3-lan.md`). Cited in `docs/_archive/benchmarks-historical/historical_v1/V1-LOCAL-BASELINE-SUMMARY.md` and `V1-LOCAL-BASELINE-ANALYSIS.md` in the same folder.
  - §11.5: optional full-G1 overnight run (see `docs/benchmarks/limitations.md`, section "Verificacao G1 completa (opcional, overnight)"). Cited in `reproduce_article/results/locked/v1_local_baseline/manifest.md` and `README.md`, in `reproduce_article/scripts/bench_phase1_locked.sh`, and in `V1-LOCAL-BASELINE-ANALYSIS.md`.
  - §11.7: `v1_stress` reproduction. Cited in `reproduce_article/results/extended/v1_stress/README.md`.
  - §11.8: `church_sum_of_squares` reproduction and framing. Cited in `docs/specs/SPEC-09-benchmarks.md`, `relativist-core/src/bench/benchmarks/church_sum_of_squares.rs` and `relativist-core/src/encoding/arithmetic.rs`.
