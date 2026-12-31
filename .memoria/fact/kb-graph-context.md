---
type: fact
description: "The Knowledge Base replaces ~280 k tokens of SDD specs with typed Markdown nodes and edges, no graph database; on 2026-12-18 only 34 of 65 live docs had frontmatter."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L9-L43" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The professional-standard design (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, §7.6, §7.6.1) retires the SDD format and replaces ~280 k tokens of specs with a KB:

- Node types (frontmatter): `concept`, `contract`, `invariant`, `decision`, `guide`, `module`, `source`.
- Typed edges: `depends_on`, `defines`, `explains`, `implements`, `verifies`, `decides`, `supersedes`, `links_to`, `see_also`; each carries `file:line` and provenance (declared / extracted / inferred).
- No graph database.

Slice K0 asked whether existing open-source tools can produce this graph from the files, leaving only thin rules to build. ADR 0001 answers it in five pieces.

Measured 2026-12-18 on `develop`:
- 65 tracked Markdown files under `docs/` outside `_archive/`; 34 start with frontmatter (`title`, `summary`, `keywords`, `modules`, `specs`, `audience`, `status`, `updated`), 31 do not; `docs/README.md` is a hand-kept catalog.
- 96 source files under `relativist-core/src` and `relativist-cli/src` match `SPEC-[0-9]{2}`, e.g. `// Coordinator FSM (SPEC-13 R19-R23)`, `/// ... (SPEC-17 R33).` Most cited: SPEC-20 (229 hits), SPEC-19 (215), SPEC-22 (201). Granularity is spec plus requirement number; no `file:line` index, no way to ask which test verifies an invariant.
- Rust workspace (2 crates, `serde_json` already used), CI on GitHub Actions, no Node toolchain yet (arrives with Starlight in K3).
