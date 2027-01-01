---
type: decision
description: "Serve agents with static `llms.txt` (starlight-llms-txt) and list the repo on GitMCP (optionally Context7) after K3; our own `kb-mcp` is deferred until K7 shows value."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L90-L128" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

ADR 0001, piece 4. Static `llms.txt` plus a hosted doc-MCP cover third-party agents at zero maintenance.

- starlight-llms-txt (K3): emits `/llms.txt`, `/llms-full.txt` and small variants; static, no runtime.
- GitMCP: zero setup for public GitHub repos; prefers `llms.txt`, falls back to `README.md`; free; per its README does not store queries. Hosted third party with slowing development; no graph semantics.
- Context7: indexes a public repo on request (`context7.com/add-library`, optional `context7.json`); free for public libraries per its docs (pricing page not verified); closed backend; retrieves docs, not graph edges.
- graphify MCP/CLI (`query`, `path`, `explain`): queries its own `graph.json`; schema mismatch, LLM-built doc nodes.
- tracey MCP (`tracey_status`, `tracey_uncovered`, ...): coverage questions only, not node content.
- `kb-mcp` (K5): the only way to get `neighbors`, `path`, `for_code`. Graph traversal is the only gap and waits for retrieval evidence (K7 level A) before we pay for it.

GitMCP and Context7 are for external discovery only, never CI.
