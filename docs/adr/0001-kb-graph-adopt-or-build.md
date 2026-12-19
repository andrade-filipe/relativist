---
status: proposed
date: 2026-12-18
decision-makers: maintainer (Filipe Andrade)
consulted: none (K0 research, agent-written; the maintainer reviews before status becomes accepted)
informed: contributors, via this PR
---

# Adopt or build the Knowledge Base graph, piece by piece

## Context and Problem Statement

The professional-standard design (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, §7.6 and
§7.6.1) retires the SDD format and replaces ~280 k tokens of specs with a **Knowledge Base (KB)**: Markdown
nodes with frontmatter (`concept`, `contract`, `invariant`, `decision`, `guide`, `module`, `source`) joined by
typed edges (`depends_on`, `defines`, `explains`, `implements`, `verifies`, `decides`, `supersedes`,
`links_to`, `see_also`), each edge carrying `file:line` and provenance (declared / extracted / inferred). There is
no graph database. Slice K0 asks: before writing any code, can existing open-source tools produce this graph
from the files, so that we build only the thin rules no tool covers?

What the corpus looks like today (measured 2026-12-18 on `develop`):
- 65 tracked Markdown files under `docs/` outside `_archive/`; 34 start with frontmatter (`title`, `summary`,
  `keywords`, `modules`, `specs`, `audience`, `status`, `updated`), 31 do not, and `docs/README.md` is a
  hand-kept catalog.
- Code cites specs in comments: 96 source files under `relativist-core/src` and `relativist-cli/src` match
  `SPEC-[0-9]{2}`, e.g. `// Coordinator FSM (SPEC-13 R19-R23)`, `/// ... (SPEC-17 R33).` The most cited are
  SPEC-20 (229 hits), SPEC-19 (215), SPEC-22 (201). Granularity is spec plus requirement number; there is no
  `file:line` index and no way to ask "which test verifies this invariant".
- Rust workspace (2 crates, `serde_json` already used), CI on GitHub Actions, no Node toolchain in the repo yet
  (it arrives with Starlight in K3).

The question is split in five pieces, decided independently below.

## Decision Drivers

- Maintainer rule: **adopt mature open source before building**; build only a thin layer where nothing covers it.
- `build` and `check` are **deterministic** (same input, same bytes) and use **no LLM**, so they can gate CI.
- Run on a 4-core laptop and on GitHub Actions; no Docker, no network, no paid API for the CI path.
- Public repository, English, permissive licenses only (the repo is Apache-2.0).
- Typed nodes and edges as in §7.6.1, with `implements` / `verifies` edges to code and tests.
- Low blast radius: nothing here may add a dependency to the shipped crates (`relativist-core`, `relativist-cli`).
- Maintenance signal: a release or commit in the last ~6 months; a single-author young project is a risk to price.

## Considered Options

Facts were collected 2026-12-18 from the GitHub API, crates.io, npm and the tools' own docs (sources in
"More Information"). "Not verified" means I could not confirm it in this pass.

| Tool | License | Last release / activity | Runtime needs |
|---|---|---|---|
| graphify (`safishamsi/graphify`, PyPI `graphifyy`) | Apache-2.0 (GitHub API; a conda listing said MIT, not reconciled) | v0.9.130, 2026-12-13; pushed 2026-12-17 | Python; code via tree-sitter, local, no LLM; **docs/PDF/images need an LLM semantic pass** |
| tracey (`bearcove/tracey`) | MIT OR Apache-2.0 | v1.4.0, 2026-05-15; last commit seen 2026-10-08; crates.io shows 1.3.0 | Rust binary, no network, no LLM; a per-workspace daemon on a Unix socket |
| duvet (`awslabs/duvet`) | Apache-2.0 | v0.4.2, 2026-04-02; pushed 2026-12-07; crates.io 0.4.3 (2026-08-04) | Rust toolchain, no network for local specs; the coverage check reads JaCoCo XML only |
| Context7 (`upstash/context7`) | MIT (MCP server only; API backend, parsing and crawling are private) | `@upstash/context7-mcp@4.9.14`, 2026-12-17 | Hosted service; a free API key is recommended for rate limits |
| GitMCP (`idosal/git-mcp`) | Apache-2.0 | no release tags; last commit 2026-05-08 | Hosted remote MCP server (`gitmcp.io`); self-hostable; uptime not verified |
| lychee | Apache-2.0 | v0.24.2, 2026-05-01; pushed 2026-12-14 | Single Rust binary; `--offline`, `--include-fragments` documented |
| markdown-link-check | ISC | v3.15.0, 2026-07-28 | Node |
| remark-lint-frontmatter-schema | ISC | v3.15.4, 2023-10-15; last push 2024-09 | Node + remark pipeline |
| ajv-cli | MIT | v5.0.0, 2021-03-28 (GitHub); npm modified 2023-04; core `ajv` 8.20.0, 2026-04-24 | Node; validates JSON, not Markdown frontmatter by itself |
| Starlight / starlight-llms-txt / starlight-links-validator | MIT / MIT / MIT | 0.43.3 (2026-12-11) / 0.12.0 (2026-09-15) / 0.27.2 (2026-12-09) | Node + Astro 7 |

### Piece 1. Graph build from Markdown + frontmatter (nodes/edges JSON)

| Option | Fit to this corpus |
|---|---|
| **graphify** | Strong on code (Rust is supported, edges tagged EXTRACTED / INFERRED, similar to our provenance). But Markdown is a **semantic (LLM) pass**, so a graph over our docs is neither deterministic nor free; its node/edge vocabulary is its own (its docs mention no user-defined types such as `invariant`); `.graphifyrc` only maps extensions to known languages. Output is `graph.json` plus communities, not our schema. |
| tracey / duvet | Not graph builders; they produce requirement coverage only (piece 3). |
| **Build thin** | A deterministic tool reads frontmatter and Markdown links and writes `target/kb/kb.json`. The schema is ours (§7.6.1), the logic is small (parse, resolve IDs and aliases, emit edges with `file:line`). |

### Piece 2. Link and frontmatter checking (`kb check`)

| Option | Fit |
|---|---|
| **lychee** | Fast, one binary, Markdown-aware, `--offline` plus `--include-fragments` for local files and anchors. Whether fragments in *local* Markdown targets resolve correctly is not verified; K1 proves it. Active. |
| markdown-link-check | Works, but Node-only and slower; lychee covers the same ground. |
| remark-lint-frontmatter-schema | Right idea (JSON Schema on frontmatter) but stale (last release 2023-10) and needs a remark toolchain. |
| ajv-cli | Stale CLI (2021); validates JSON files, so frontmatter would first have to be extracted. |
| **JSON Schema + a Rust validator inside the thin tool** | The schema file is the standard, declarative, reusable by the K3 site; validation runs on the frontmatter the builder already parsed. Candidate crate: `jsonschema` (0.66.1, 2026-12-14; its license not verified here). |
| **Build thin (graph rules)** | Orphans, dangling `depends_on` / `see_also` IDs, alias collisions, duplicate IDs, `invariant` without `verified_by`: these are properties of the *graph*, so no link checker or schema validator can see them. |

### Piece 3. Requirement / invariant ↔ code ↔ test coverage (`implements` / `verifies`)

| Option | Fit |
|---|---|
| **tracey** | Requirements are Markdown paragraphs marked `r[dotted.id]`; code and tests carry `// r[impl dotted.id]` and `// r[verify dotted.id]` (also `depends`, `related`). `tracey query status / uncovered / untested / stale / validate` (non-zero exit on errors, `--deny warnings` for warnings), version suffixes (`r[id+3]`) that mark stale references when text changes, an LSP and an MCP server. Rust is a first-class language; `test_include` restricts test files to `verify`. Matches our edges almost one to one. Risks: young (1.x since early 2026), mostly a single organization, a daemon process, and a CLI JSON output I could not confirm (not verified). |
| duvet | Links code to **quoted spec text** (`//= spec-url#section` followed by `//# copied requirement text`), keyed to RFC-style documents with RFC 2119 keywords; coverage execution check reads JaCoCo XML only. It would force us to copy requirement text into comments, the opposite of the token budget. Its snapshot-in-CI idea is good, but the model does not fit. |
| graphify | Has no requirement-coverage concept. |
| Build thin | Scanning `// r[impl ...]`-style comments is ~tens of lines of code; the hard parts (stale detection, version bumps, editor support) are what tracey already ships. |

### Piece 4. Serving docs to agents (MCP / llms.txt)

| Option | Fit |
|---|---|
| **starlight-llms-txt** (with K3) | Emits `/llms.txt`, `/llms-full.txt` and small variants from the Starlight site; static, no runtime. |
| **GitMCP** | Zero setup for any public GitHub repo; prefers `llms.txt`, falls back to `README.md`; free; does not store queries (per its README). Hosted third party with slowing development; no graph semantics. |
| **Context7** | Indexes a public repo on request (`context7.com/add-library`, optional `context7.json`); free for public libraries per the docs (pricing page not verified); closed backend. Retrieval of docs, not of graph edges. |
| graphify MCP / CLI | Queries *its* `graph.json` (`query`, `path`, `explain`); schema mismatch and LLM-built doc nodes. |
| tracey MCP | Coverage questions only (`tracey_status`, `tracey_uncovered`, ...), not retrieval of node content. |
| **Build `kb-mcp`** (K5) | The only way to get `neighbors`, `path`, `for_code`; deferred by design until K7 level A shows retrieval value. |

### Piece 5. Human site

Starlight is already chosen (design §7.6). This ADR only confirms plugins: `starlight-llms-txt` 0.12.0 (peers:
`astro ^7`, `@astrojs/starlight >=0.41.0`) and `starlight-links-validator` 0.27.2 (peers: `astro >=7.2.10`,
`@astrojs/starlight >=0.42.0`) are MIT, released within the last 3 months, and compatible with Starlight 0.43.3.
Pagefind search is the Starlight default per its documentation (not re-verified here).

## Decision Outcome

| Piece | Decision | Next slice |
|---|---|---|
| 1. Graph build | **Build thin.** Do not adopt graphify in the pipeline. | K1: `cargo xtask kb build` |
| 2. Link / frontmatter check | **Adopt lychee** for links and anchors; **build thin** for schema and graph rules (JSON Schema file + validator crate). | K1 report-only, K2 as errors |
| 3. Requirement coverage | **Adopt tracey** as the annotation grammar and coverage gate; no duvet. | K1 spike; K8 gate |
| 4. Agent serving | **Adopt** `starlight-llms-txt`; list the repo on **GitMCP** (and optionally Context7) after K3; **defer** `kb-mcp`. | K3; K5 deferred |
| 5. Human site | **Confirm** `starlight-llms-txt` + `starlight-links-validator`. | K3 |

Why, in one line each:
1. graphify cannot read our typed Markdown graph without an LLM, and its schema is not ours; the builder is
   small and the schema is the product. graphify stays a maintainer's exploration tool (`/graphify`), never a CI step.
2. Link checking is a solved problem (lychee). Schema and graph integrity are specific to §7.6.1; they run on data
   the builder already holds, so they live in the same tool, with the schema as a standalone JSON Schema file.
3. tracey's `r[impl id]` / `r[verify id]` is the mature, Rust-native version of exactly our `implements` /
   `verifies` edges, and M7 (rewrite `SPEC-NN` comments to node IDs) can emit this syntax directly. duvet's
   quote-the-text model costs tokens and fits RFC-style specs, not invariants.
4. Static `llms.txt` plus a hosted doc-MCP cover third-party agents at zero maintenance. Graph traversal is the
   only gap, and it waits for evidence (K7) before we pay for it.

### Shape of the thin layer (the only code this ADR commits us to)

- Location: an `xtask` workspace member (`publish = false`), so `relativist-core` and `relativist-cli` gain no
  dependency. Rust, because K1 must run in the existing Rust CI without Node. Dependencies to be chosen in K1 (a
  Markdown parser such as `pulldown-cmark` 0.13.6, a maintained YAML crate; `serde_yaml` is deprecated on crates.io,
  so avoid it, and a schema validator).
- Deterministic: sorted traversal, no clocks, no network, stable JSON key order; `kb.json` carries no timestamps.
- Annotation grammar is tracey's, so the builder can scan the same `r[impl|verify id]` comments for edges and
  `file:line`, independent of tracey's output format.
- Size is a hypothesis to measure in K1, not a promise.

### Consequences

Good:
- One schema, one build, deterministic output; CI needs only `cargo` plus two prebuilt binaries (lychee, tracey).
- The ~1,731 `SPEC-NN` references migrate once (M7) into a syntax a maintained tool already understands, with
  stale-reference detection for free (`+version`).
- No LLM and no network in the CI path; graphify and the doc-MCP services are optional layers on top.
- Starlight, llms.txt and link validation are plugins, not code we own.

Bad / risks:
- tracey is young and has a daemon model; mitigation: pin the version, treat its output as one input (the thin
  builder scans the same grammar itself), and keep K8 deferred until the K1 spike is read.
- We own a small amount of code (parser, schema glue, graph rules) and a JSON Schema to keep in sync with the
  templates (M1).
- Two ID spaces briefly coexist (`SPEC-NN` and node IDs) until M7; `aliases` carry that (design §7.6.1).
- tracey requires IDs with at least one dot (`invariant.strong-confluence`) and markers at column 0 or in a
  blockquote; the node templates (M1) must respect that.
- GitMCP and Context7 are third-party hosted services; we depend on them only for external discovery, never for CI.
- graphify's popularity is not a signal for this use case; do not let it creep into the gate.

### Confirmation

K0 is confirmed when this ADR is merged. K1 proves the decisions with commands, all offline:

```
cargo xtask kb build && cargo xtask kb build --out /tmp/kb2.json \
  && cmp target/kb/kb.json /tmp/kb2.json                       # deterministic: identical bytes
jq '{nodes: (.nodes|length), edges: (.edges|length)}' target/kb/kb.json
cargo xtask kb check                                           # report only: counts, orphans, dangling refs
lychee --offline --include-fragments 'docs/**/*.md'            # links and anchors (report-only in K1)
tracey query status && tracey query validate                   # spike on the M2 pilot cluster
```

Pass criteria: the build is byte-identical twice; `kb check` prints the report without failing CI; lychee resolves
a known good local anchor and flags a seeded bad one; tracey reports the pilot's invariants as covered or
uncovered with at least one `impl` and one `verify` found. If lychee does not resolve local Markdown fragments,
or tracey cannot be pinned reproducibly on GitHub Actions, this ADR is superseded by 0002 for that piece only.

## More Information

All accessed 2026-12-18 (GitHub API `repos/...`, `releases`, `commits`; crates.io and npm registries).
- Design: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.6, §7.6.1.
- graphify: https://github.com/safishamsi/graphify (README; https://docs.graphify.com/concepts/supported-inputs).
  Not verified: whether any deterministic path exists for Markdown frontmatter.
- tracey: https://github.com/bearcove/tracey (README, `docs/content/guide/cli-reference.md`,
  `writing-specs.md`); crates.io `tracey` 1.3.0. Not verified: machine-readable (JSON) output of `tracey query`.
- duvet: https://github.com/awslabs/duvet (README, `guide/src/specifications.md`); crates.io `duvet` 0.4.3.
- Context7: https://github.com/upstash/context7 and https://context7.com/docs/adding-libraries.
- GitMCP: https://github.com/idosal/git-mcp (README FAQ). Not verified: current hosted-service availability.
- lychee: https://github.com/lycheeverse/lychee and https://lychee.cli.rs/guides/cli/.
- markdown-link-check: https://github.com/tcort/markdown-link-check.
- remark-lint-frontmatter-schema: https://github.com/JulianCataldo/remark-lint-frontmatter-schema.
- ajv-cli: https://github.com/ajv-validator/ajv-cli; npm `ajv` 8.20.0.
- Starlight and plugins: https://github.com/withastro/starlight,
  https://github.com/delucis/starlight-llms-txt, https://github.com/HiDeoo/starlight-links-validator
  (peer dependencies read from the npm registry).
- Corpus counts: `grep -rhoE 'SPEC-[0-9]{2}[^ ]*' relativist-core/src | sort | uniq -c | sort -rn` on `develop`
  (commit 65f4d08).
