---
type: decision
description: "The only code ADR 0001 commits to is a deterministic `xtask` workspace member (`publish = false`) in Rust, so shipped crates gain no dependency."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L129-L177" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:25Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Shape of the thin layer:

- `xtask` member, `publish = false`. Rust, because K1 must run in the existing Rust CI without Node.
- Dependencies the ADR left to choose in K1: a Markdown parser (e.g. `pulldown-cmark` 0.13.6), a maintained YAML crate (avoid `serde_yaml`, deprecated on crates.io), a schema validator. In place now: `serde-saphyr` for YAML and `jsonschema` for the schema; no Markdown parser crate, since `xtask/src/kb/links.rs` scans the wikilinks itself.
- Deterministic: sorted traversal, no clocks, no network, stable JSON key order; `kb.json` has no timestamps.
- Planned, not implemented: the annotation grammar is tracey's, so that the builder could scan the same `r[impl|verify id]` comments for edges and `file:line`, independent of tracey's output format. Today the `implements` and `verifies` edges come from the frontmatter fields `modules` and `verified_by`, and their `file:line` is the place in the node file where the edge is written.
- Its size was a hypothesis to measure in K1, not a promise.
