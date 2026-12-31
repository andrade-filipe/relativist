---
type: decision
description: "ADR 0001 chose tracey's `r[impl id]` / `r[verify id]` grammar and gate for requirement ↔ code ↔ test coverage, but it is not adopted yet (spike moved to K8); duvet rejected because it copies spec text into comments."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L70-L89,L90-L128" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:25Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

ADR 0001, piece 3. The plan was K1 spike; K8 gate. The spike was not done in K1 and moved to K8, which is itself deferred.

Not adopted yet: no code, test or CI job uses tracey or `r[impl]` / `r[verify]` comments. Today `xtask` takes the `verifies` and `implements` edges from the frontmatter fields `verified_by` and `modules`.

Why it was chosen: tracey matches our `implements` / `verifies` edges almost one to one:
- Requirements are Markdown paragraphs marked `r[dotted.id]`; code and tests carry `// r[impl dotted.id]`, `// r[verify dotted.id]` (also `depends`, `related`).
- `tracey query status / uncovered / untested / stale / validate`: non-zero exit on errors, `--deny warnings` for warnings.
- Version suffixes (`r[id+3]`) flag stale references when text changes. LSP and MCP server. Rust is first-class; `test_include` restricts test files to `verify`.
- The ADR noted that M7 (rewriting `SPEC-NN` comments to node IDs) can emit this syntax directly. The W3 plan (2026-12-24) has M7 write the plain id instead (`invariant/port-linearity`), because the spike moved to K8 and tracey ids need a dot.

Risks at decision time: young (1.x since early 2026), mostly one organization, a daemon process, CLI JSON output not verified.

Rejected:
- duvet: links code to quoted spec text (`//= spec-url#section` then `//# copied requirement text`), keyed to RFC-style documents with RFC 2119 keywords; its execution coverage check reads JaCoCo XML only. Copying requirement text into comments defeats the token budget. Its snapshot-in-CI idea is good; the model does not fit invariants.
- graphify: no coverage concept.
- Building it: scanning `// r[impl ...]` comments is ~tens of lines, but stale detection, version bumps and editor support are what tracey already ships.
