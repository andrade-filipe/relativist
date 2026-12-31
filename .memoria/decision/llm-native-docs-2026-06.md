---
type: decision
description: "Partly out of date, open the note: Approved by the author 2026-06-26: specs move to `docs/specs/`, `reproduce_article/` stays at root, English is canonical, docs are a catalogued set with frontmatter, and code↔doc links stay light."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L1-L58" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
---
**Since the switch to `AGENTS.md`:** The RPI (Research → Plan → Implement) pipeline that the note says uses the docs is gone, and every agent now starts from one page, AGENTS.md, with the pull request as the state of the work (AGENTS.md, CONTRIBUTING.md).

Approved on branch `docs/llm-native-documentation`, "implementation in progress" when written.

**Later change, still pending:** the 2026-12-17 design (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, §7.6 and §7.6.1) retires the SDD format. It plans, in stages M0–M8, to distil the specs into Knowledge Base nodes and then remove `docs/specs/` from the tree, with `SPEC-NN` IDs surviving only as `aliases`. On 2026-12-26 `docs/specs/` is still in the tree, its index marked "Retired (2026-12), being migrated", and each spec stays the reference until its cluster is migrated. The Knowledge Base inherits the frontmatter and catalog from this design.

**Problem:** the docs are used by an LLM-driven RPI workflow (Research → Plan → Implement) that needs exactly the right context fast. They were sprawling (≈70 live files, 1,109 archived), mixed PT-BR/English, redundant across clusters, and `specs/` plus `reproduce_article/` cluttered the root. Goal: compact, precise, non-redundant, keyword-searchable docs, a machine-readable catalog, and code connected to docs (module → spec → doc).

**Living source of truth, in order of precedence:** the code, then the specs, then the archived history.

| Decision | Choice |
|---|---|
| Placement | `specs/` → `docs/specs/`; `reproduce_article/` stays at root (runnable scripts + 500 MB data, wired into 5 test path-guards) |
| Language | English canonical; PT-BR originals preserved in `docs/_archive/` |
| Shape | Catalogued set of small focused docs with YAML frontmatter, fronted by one catalog, `docs/README.md`; not a monolith |
| Code↔doc depth | Light: module→doc catalog, rustdoc pointers, fix 8 stale source refs; keep `SPEC-NN` IDs (1,634 refs untouched) |

The catalog is the single entry point. It tables every live doc (title · summary · keywords · path) by category, with cross-indexes by module and by keyword, so a keyword `grep docs/README.md` lands on the exact file. Predictable `##`/`###` headings and kebab-case filenames keep deep links and keyword scoping reliable.

Frontmatter of every live doc:
```yaml
---
title: Reduction engine
summary: The six interaction rules, dispatch, and the reduce_all/reduce_n loop.
keywords: [reduction, interaction rules, annihilation, commutation, erasure, redex, reduce_all]
modules: [reduction]          # code modules this doc explains (the code↔doc link)
specs: [SPEC-03, SPEC-01]     # related formal specs
audience: [contributor, llm]
status: reference             # reference | guide | draft
updated: 2026-06-26
---
```
