---
type: rule
description: "Partly out of date, open the note: Keep only harness parts that are used, turn ignored \"must\" lines into hooks or CI checks, and record in a harness-table column which model limitation each component covers."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L386-L411" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A change to what judges (.claude/, AGENTS.md, check.sh, .github/ and the rest) does not merge like any other, because it needs the maintainer's Code Owner approval, and the RPI agents and packs are gone (.github/CODEOWNERS).

Pillar 8 of the professional-standard design (§7.8).

- **H1** (approval): slim `.claude/` (~556 KB at design time, half imported material unused since June): archive unused skills/packs, keep what RPI uses. Done: only skills referenced by agents or docs are listed.
- **H2** (agent): turn `CLAUDE.md` "must" lines that agents ignore into hooks or CI checks (pure core, no `println!`, TDD order). Done: each rule maps to a check in a table in `AGENTS.md`.
- **H3** (agent): keep `docs/_archive` and `reproduce_article/results` out of agent reads. The design said `.claudeignore`, which Claude Code ignores; the W3 plan (`docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`, Task 19) uses a `Read` deny rule in `.claude/settings.json` for `reproduce_article/results` and leaves `docs/_archive` readable until P3.
- **H4** (agent): every harness component records which model limitation it covers; when the model changes, re-run the eval without it (P19). Done: a column in the harness table.

Check: each slice's done criterion above. The design (slice E9) also required every harness change to pass the change gate before merging.

A harness change having to pass the evals gate was the rule until 2026-12, when it was retired; a harness change now merges into `develop` like any other, once the required checks and an automatic review pass.
