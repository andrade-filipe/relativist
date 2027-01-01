---
type: decision
description: "The 2026-06 design planned to keep and translate core docs, add `architecture/` and `theory/`, and archive non-Relativist surveys, historical benchmarks and unshipped design docs."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L59-L103" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Target layout:**
- `docs/README.md`: catalog and cross-indexes (replaces `INDEX.md`).
- `specs/`: 28 formal specs moved from root, IDs kept, with `specs/README.md`.
- `architecture/overview.md`: BSP model, layers, dependency direction, coordinator/worker FSMs (from SPEC-13 and PESQ-024); `architecture/modules.md`: module → spec → doc (14 modules, 13 CLI subcommands).
- `theory/interaction-combinators.md`: 3 symbols, 6 rules, strong confluence (SPEC-00, SPEC-03); `theory/invariants.md`: T1–T7, D1–D6, I1–I5, G1 (SPEC-01, English rewrite of `reference/invariants`, which merges or redirects into it).
- `guides/`: the 11 PT-BR guides translated and condensed.
- `reference/`: `cli.md` (13 subcommands and flags, authored from code), `file-formats.md` (.bin / .ic / .json), `troubleshooting.md`, `next-steps.md` (kept, already English).
- `benchmarks/`: methodology, limitations, break-even.
- `operations/`: `docker.md` (from `DOCKER.md`), `security-observability.md` (tiers, tracing/metrics, from SPEC-10/11).
- `roadmap.md` (light touch), `theory-bridge.md` (TCC link).

**Keep / rewrite in English:** guides, `reference/{cli,file-formats,troubleshooting}`, `benchmarks/{README,limitations,phase-1/2/3,DATA-COLLECTION-PLAN,campaigns/{v1-local-baseline,stress-curve}}`, `analysis/D011`, demos (stay PT-BR, English summaries in the catalog), ROADMAP, theory-bridge, next-steps.

**Archive:** `pesquisa/` PESQ-001..022 (landscape, framework, pattern, observability, security, testing surveys, not Relativist-specific); PESQ-023/024 after use as source for `architecture/overview.md`; `benchmarks/historical_v1/*`; `benchmark-relevance-analysis.md`; `campaigns/{v1-stress,church-sum-of-squares}`; `pipeline.md` (covered by guides); `superpowers/specs/` designs of unshipped features (keep open-source-launch and this design; keep horner-method-explainer as theory source, then archive).
