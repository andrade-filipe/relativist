---
type: decision
description: "Partly out of date, open the note: Build the graph with our own thin `cargo xtask kb build`; graphify needs an LLM for Markdown and has its own schema, so it never runs in CI."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L44-L69,L90-L128" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** K1 is no longer the next slice, because `cargo xtask kb build` already exists and writes `target/kb/kb.json` (xtask/src/main.rs, CHANGELOG.md).

ADR 0001, piece 1; next slice K1.

The thin deterministic tool reads frontmatter and Markdown links and writes `target/kb/kb.json`. The logic is small (parse, resolve IDs and aliases, emit edges with `file:line`); the schema (§7.6.1) is ours and is the product.

Rejected:
- graphify: strong on code (Rust supported, EXTRACTED / INFERRED edges, similar to our provenance), but Markdown is a semantic LLM pass, so a docs graph is neither deterministic nor free. Its vocabulary is its own (docs mention no user-defined types such as `invariant`); `.graphifyrc` only maps extensions to known languages; output is `graph.json` plus communities.
- tracey and duvet: not graph builders, only requirement coverage.

graphify stays a maintainer's exploration tool (`/graphify`). Its popularity is not a signal for this use case; do not let it creep into the gate.
