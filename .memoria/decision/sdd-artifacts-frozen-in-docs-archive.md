---
type: decision
description: "SDD process artifacts live read-only in `docs/_archive/`; guides, reference, benchmarks and analysis stay live, research notes were archived too, and the specs are in `docs/specs/`, retired and being migrated to `docs/kb/`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L50-L82,L178-L194" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:41Z" }
---
Author's decision (2026-06-25): archive inside the repository, with a README marking it frozen/historical and explaining provenance. Specs were to be treated as curated reference and kept prominent.

- Archived (structure preserved, moved with `git mv`): `backlog/`, `tests/`, `reviews/`, `spec-reviews/`, `plans/`, `handoffs/`, `briefings/`, `qa/`, `next-steps.md`, `progress.md`, `WORKFLOWS.md` (SDD pipeline doc).
- Planned on 2026-06-25 as live and curated: `docs/guides/`, `docs/reference/`, `docs/benchmarks/`, `docs/analysis/`, `docs/pesquisa/` (research notes, valuable to readers), `roadmap.md`, `INDEX.md` (to be rewritten).
- Also planned then: `specs/` stays top-level as first-class design reference.

What is in place now (read on 2026-12-26) differs from that plan in three points:

- The research notes are not live: they are in `docs/_archive/research/pesquisa/`. The v0.23.0 changelog records the move of research notes to `docs/_archive/`.
- `docs/INDEX.md` does not exist; the documentation catalog is `docs/README.md`.
- The specs are in `docs/specs/`, not in a top-level `specs/` (moved in v0.23.0). `docs/specs/README.md` marks them as retired (2026-12) and being migrated to `docs/kb/`; until a cluster is migrated, its spec stays the reference for it.
