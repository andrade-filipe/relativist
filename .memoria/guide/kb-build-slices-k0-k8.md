---
type: guide
description: "KB slices K0–K8 each have a done-when; K5 (kb-mcp) and K8 (coverage ratchet) are deferred until K7 level A shows retrieval value, and K6, K7 and paid runs need approval."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L311-L343" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| ID | Slice | Done when | Lane |
|---|---|---|---|
| K0 | One-afternoon adopt-before-build check: can an existing tool produce the knowledge graph from these files? Candidates: graphify (already in the maintainer's toolbox), tracey/duvet (requirement ↔ code coverage), Context7/GitMCP (docs over MCP for public repos). Build only the thin rules no tool covers | a short ADR records adopt/build per piece | agent |
| K1 | `kb build` (deterministic, no LLM) → `target/kb/kb.json`; `kb check` report-only (counts, orphans, dangling refs) | report prints in CI without failing it | agent |
| K2 | New frontmatter on live docs (`id`, `type`, `diataxis`, `see_also`), generated catalog | `kb build && git diff --exit-code docs/README.md` clean; core `kb check` rules are errors | agent |
| K3 | Starlight site (`starlight-llms-txt`, `starlight-links-validator`, Pagefind) fed by a sync from `docs/`, on GitHub Pages | `/llms.txt` and per-page Markdown respond; link validator clean | agent |
| K4 | rustdoc published under `/api/`, gated by `RUSTDOCFLAGS="-D warnings"` | gate green | agent |
| K5 | *Deferred:* `kb-mcp` (stdio): `search`, `get`, `neighbors`, `path`, `for_code`, `coverage` | `neighbors invariant/strong-confluence` returns ≥1 `implements` and ≥1 `verifies` | agent |
| K6 | `AGENTS.md` (~40–100 lines, an index, canonical for all harnesses) with `CLAUDE.md` pointing at it; ADR folder with MADR | `AGENTS.md` exists; first ADR records this standard | approval |
| K7 | KB eval level A (E10) and, with an OK per paid run, level B inside the harness evals (arms: no KB / docs only / graph / graph+MCP) | level A in CI | approval (level B spends) |
| K8 | *Deferred:* coverage ratchet, every contract and invariant has `implements` and `verifies` edges | `kb check` fails on a new uncovered one | agent |
