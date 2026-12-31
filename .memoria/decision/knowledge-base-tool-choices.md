---
type: decision
description: "Planned knowledge base: typed Markdown replaces the SDD specs, existing graph tools are evaluated before building `kb`, and `kb-mcp` is deferred."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L600-L621" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Tool | Use | License | Where | Wave | Status |
|---|---|---|---|---|---|
| Markdown + typed frontmatter (concept, contract, invariant, decision, guide) | the knowledge itself, replacing SDD specs | — | repo | W2/W3 | adopt |
| graphify / tracey / duvet / Context7 | candidates for graph and requirement coverage before writing our own (K0) | various | — | W2 | evaluate (K0) |
| `kb build` / `kb check` | graph build and gate, only what no tool covers | own (thin) | CI, report → required | W2/W3 | adopt (after K0) |
| Starlight + `starlight-llms-txt` + `starlight-links-validator` + Pagefind | site, `llms.txt`, link check, search; GitHub Pages | MIT | CI + Pages | W3 | adopt |
| rustdoc (`-D warnings`) | API reference under `/api/` | MIT/Apache-2.0 | CI | W3 | adopt |
| MADR 4.0 | decision records | CC0/MIT | repo | W3 | adopt |
| `AGENTS.md` | short index for every harness; `CLAUDE.md` points at it | — | repo | W3 | adopt |
| `kb-mcp` | graph queries for agents over MCP | own | agent sessions | — | deferred (after K7) |
