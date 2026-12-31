---
type: decision
description: "Links and anchors were decided to go to lychee, which is not wired yet; the frontmatter schema (JSON Schema + Rust validator) and graph rules are in place in our thin tool, `xtask`."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L70-L89,L90-L128" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:25Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

ADR 0001, piece 2. The plan was K1 report-only, K2 as errors. In place now: CI runs `cargo xtask kb check --strict`, so an error finding in the schema or graph rules fails the job. The lychee part is not in place: no workflow or `xtask` code runs it, and `docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md` lists an offline link check with `lychee` as still to be added.

- Decided, not wired yet: adopt lychee: fast single binary, Markdown-aware, `--offline` and `--include-fragments` for local files and anchors, active. Not verified at decision time whether fragments in local Markdown targets resolve; the ADR left that for K1 to prove.
- Frontmatter: a standalone JSON Schema file (declarative, reusable by the K3 site), `docs/kb/_schema/node.schema.json`, validated inside the thin tool on already parsed frontmatter. The candidate crate was `jsonschema` (0.66.1, 2026-12-14; license not verified at decision time); `xtask` uses it.
- Graph rules built by us: orphans (a warning), dangling `depends_on` IDs, alias collisions, duplicate IDs, `invariant` (and `contract`) without `verified_by` unless the body has a `gap:` line. The ADR also planned dangling `see_also` IDs; the node schema has no `see_also` field today, so that rule does not exist. They are graph properties that no link checker or schema validator can see.

Rejected: markdown-link-check (Node-only, slower, same ground); remark-lint-frontmatter-schema (right idea, last release 2023-10, needs a remark toolchain); ajv-cli (stale since 2021, validates JSON files, so frontmatter would need extraction first).
