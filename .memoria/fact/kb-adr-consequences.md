---
type: fact
description: "Partly out of date, open the note: ADR 0001 expected CI to need only cargo plus lychee and tracey; today it runs only cargo (lychee not wired, tracey deferred to K8). The main risks it named are tracey's youth and daemon, its dotted-ID rule, and two ID spaces until M7."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L129-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no separate knowledge-base CI job any more: `cargo test -p xtask` and `cargo xtask kb check --strict` are the `xtask` and `kb` steps of `./check.sh` (check.sh), which CI runs as `line / check` (.github/workflows/pr.yml).

These are the consequences ADR 0001 expected (2026-12), not all in place. Today the knowledge-base CI job runs only `cargo test -p xtask` and `cargo xtask kb check --strict`: lychee is not wired yet, and the tracey spike moved to K8, which is deferred.

Good:
- One schema, one build, deterministic output; CI would need only `cargo` plus two prebuilt binaries (lychee, tracey).
- The ~1,731 `SPEC-NN` references would migrate once (M7) into a syntax a maintained tool understands, with stale detection free (`+version`). M7 is not done and has no date; the W3 plan (2026-12-24) has it write plain node ids, not tracey syntax.
- No LLM or network in the CI path; graphify and doc-MCP services are optional layers.
- Starlight, llms.txt and link validation are plugins, not our code.

Risks:
- tracey is young with a daemon model. Planned mitigation: pin the version, treat its output as one input (our builder would scan the same grammar; it does not today, and takes these edges from the frontmatter `verified_by` and `modules`), keep K8 deferred until the K1 spike is read (the spike itself later moved to K8).
- We own a parser, schema glue, graph rules and a JSON Schema to keep in sync with the templates (M1).
- `SPEC-NN` and node IDs coexist until M7; `aliases` carry that (§7.6.1).
- tracey requires IDs with at least one dot (`invariant.strong-confluence`) and markers at column 0 or in a blockquote; the ADR asked the node templates (M1) to respect this. Node ids today are `<type>/<kebab-slug>`, with no dot, so adopting tracey still has to solve it.
- GitMCP and Context7 are third-party hosted services; the ADR depends on them only for external discovery, never for CI.
