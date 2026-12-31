---
type: fact
description: "Snapshot of 2026-12-18 licenses, versions and runtime needs of the tools weighed for the KB."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L44-L69" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Collected from the GitHub API, crates.io, npm and the tools' docs. "Not verified" means unconfirmed in that pass.

| Tool | License | Release / activity | Needs |
|---|---|---|---|
| graphify (`safishamsi/graphify`, PyPI `graphifyy`) | Apache-2.0 (GitHub API; a conda listing said MIT, not reconciled) | v0.9.130, 2026-12-13; pushed 2026-12-17 | Python; code via tree-sitter, local, no LLM; docs/PDF/images need an LLM pass |
| tracey (`bearcove/tracey`) | MIT OR Apache-2.0 | v1.4.0, 2026-05-15; last commit seen 2026-10-08; crates.io shows 1.3.0 | Rust binary, no network or LLM; per-workspace daemon on a Unix socket |
| duvet (`awslabs/duvet`) | Apache-2.0 | v0.4.2, 2026-04-02; pushed 2026-12-07; crates.io 0.4.3 (2026-08-04) | Rust toolchain, no network for local specs; coverage check reads JaCoCo XML only |
| Context7 (`upstash/context7`) | MIT (MCP server only; API backend, parsing, crawling private) | `@upstash/context7-mcp@4.9.14`, 2026-12-17 | hosted; free API key recommended for rate limits |
| GitMCP (`idosal/git-mcp`) | Apache-2.0 | no release tags; last commit 2026-05-08 | hosted remote MCP (`gitmcp.io`); self-hostable; uptime not verified |
| lychee | Apache-2.0 | v0.24.2, 2026-05-01; pushed 2026-12-14 | single Rust binary |
| markdown-link-check | ISC | v3.15.0, 2026-07-28 | Node |
| remark-lint-frontmatter-schema | ISC | v3.15.4, 2023-10-15; last push 2024-09 | Node + remark |
| ajv-cli | MIT | v5.0.0, 2021-03-28 (GitHub); npm modified 2023-04; core `ajv` 8.20.0, 2026-04-24 | Node; validates JSON only |
| Starlight / starlight-llms-txt / starlight-links-validator | MIT / MIT / MIT | 0.43.3 (2026-12-11) / 0.12.0 (2026-09-15) / 0.27.2 (2026-12-09) | Node + Astro 7 |
