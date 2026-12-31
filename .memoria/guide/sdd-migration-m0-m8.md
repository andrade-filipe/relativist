---
type: guide
description: "Partly out of date, open the note: Migration runs M0 freeze tag → M1 templates and ledger → M2/M3 pilot with maintainer OK → M4/M5 cluster rollout and eval → M6 ADR mining → M7 code refs → M8 removal; M7 and part of M6 have no date."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L344-L385" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The SDD agents, packs and RPI pipeline that M8 would remove or update are already gone from `.claude/` (only `.claude/settings.json` is left), and `docs/_archive/` is kept as history that must not be edited, not removed (AGENTS.md).

| ID | Slice | Done when | Lane |
|---|---|---|---|
| M0 | `git tag sdd-archive-2026-12` on `develop` before anything moves; `docs/specs/README.md` says "retired, being migrated" | tag exists on GitHub | agent |
| M1 | Node templates (concept, contract, invariant, decision, guide) with frontmatter (`id`, `type`, `aliases`, `modules`, `verified_by`, `depends_on`) and a migration ledger, one row per old requirement → node / test / dropped + reason | templates and ledger schema committed; `kb check` validates them | agent |
| M2 | Pilot: SPEC-02 (net), SPEC-03 (reduction) and their SPEC-01 invariants; distil, fill ledger, link tests | ledger covers 100% of pilot requirements; M5 gold questions answer as well from nodes as from specs; words and tokens before/after recorded | approval |
| M3 | Maintainer reviews node shape and a sample of "dropped" rows | maintainer's OK | human |
| M4 | Roll out in dependency order, one PR per cluster: core (00, 01, 04, 05) → protocol (06, 17, 18, 19) → distribution (13, 15, 16, 20, 24) → data (12, 14, 21, 22, 23, 27) → ops (07, 08, 09, 10, 11) → product (25, 26) | each PR passes M5 and `kb check` | agent per cluster, after M3 |
| M5 | ~60 gold questions written from old specs by one agent; another answers from old corpus and new KB; graded against source; tokens read counted | new accuracy ≥ old with fewer tokens; a lost answer is fixed before merge | agent (eval) |
| M6 | Mine `docs/_archive/` for decisions still in force → ADRs (expect tens, not hundreds) | ADR list reviewed by maintainer | approval |
| M7 | `SPEC-NN` comments → node IDs, scripted, one PR; aliases stay as fallback | `grep -r "SPEC-[0-9]" src` returns 0 or only documented aliases | agent |
| M8 | Remove `docs/specs/`, `docs/_archive/`, SDD agents/packs in `.claude/`; update `CLAUDE.md`/`AGENTS.md`, `CONTRIBUTING.md`, `docs/README.md` and RPI agents to read the KB | tree free of SDD artefacts; harness eval vs W2 baseline is *better* or *inconclusive*, never *worse* | approval |

Order: M0–M1 right after K0/K1 (W2), M2–M3 in W2; then M4, M5, the part of M6 that W3b needs, and M8 in W3b, after the W3a site (built on the new nodes, not the old specs).

M8's harness-eval condition reflects the evals gate, which was the rule for harness changes until 2026-12 and is retired; these sources name no replacement.
