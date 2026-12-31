---
type: fact
description: "The 2026-06 docs design planned seven phases plus `doc-curator` and `doc-catalog` under `.claude/`, with `docs/architecture/modules.md` as the code↔doc bridge and no behaviour change."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-26-llm-native-documentation-design.md#L104-L152" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Code↔doc bridge:** `docs/architecture/modules.md` maps each of 14 modules and 13 CLI subcommands → SPEC-NN → canonical doc. `lib.rs` / `main.rs` `//!` gain one line pointing to it; no mass rustdoc rewrite (the 98 module `//!` blocks stay).

**Tooling under `.claude/`**, after surveying community examples with `/npx-skills-search` and `/npx-skillfish-search`; both plug into the RPI "update the living docs" step:
- `doc-curator` skill: frontmatter schema, compactness (no redundancy, keyword-first, stable anchors), update the catalog when a doc is added or moved.
- `doc-catalog` agent or skill: regenerates/validates `docs/README.md` from frontmatter; flags docs missing frontmatter or absent from the catalog.

**Phases:**
1. `git mv specs → docs/specs`; fix 28 markdown `specs/` link refs, README/CLAUDE/CONTRIBUTING/INDEX and the 8 code refs; build and test green.
2. `git mv` archive-classified docs into `docs/_archive/`.
3. Author core in English with frontmatter: `architecture/{overview,modules}`, `theory/{interaction-combinators,invariants}`, `reference/{cli,file-formats}`, catalog.
4. Translate and compact guides (parallel subagents; core and catalog authored centrally for coherence).
5. Frontmatter on every surviving live doc; catalog and cross-indexes.
6. Skill searches → `doc-curator` + `doc-catalog`.
7. `cargo build`/`test` green; link sweep (live→live, live→archive, spec paths); every live doc catalogued with frontmatter; update CLAUDE.md/CONTRIBUTING pointers; final commits.

Non-goal: any code behaviour change beyond the stale comment refs.
