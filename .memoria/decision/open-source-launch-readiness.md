---
type: decision
description: "The 2026-06-25 launch cleanup chose Apache-2.0 over MIT, RPI over SDD (RPI mandatory only until 2026-12), quarantined history without rewriting it, and allowed no source behaviour changes (tests stay green)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L1-L49" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Design by Filipe Andrade Nascimento (with Claude Code, autonomous run), 2026-06-25, branch `chore/open-source-launch-readiness`. Status as written: approved, implementation in progress. **Why:** the TCC article (graded 10) publicly promises Relativist is open source, so strangers will read, clone, fork and try to reproduce or extend it.

**Problems then**
- 3,283 tracked files; `results/` alone 1,873, with ~500 MB+ of binary `.bin` baseline outputs in history (89 MB files × 3 baseline snapshots).
- ~1,100 docs files, mostly SDD process artifacts (`backlog/archive` 425, `tests/archive` 402, `reviews/archive` 85, `spec-reviews/archive` 69): useful as the author's history, noise to a newcomer or a focused LLM.
- `scripts/` and `results/` at the root: the article needs them reproducible while the code keeps moving without tripping over frozen artifacts.
- No `SECURITY.md`, `CODE_OF_CONDUCT.md`, `GOVERNANCE.md` or `NOTICE`; MIT license (author worried about being "robbed"); CONTRIBUTING still taught SDD.

**Decided**
- Clean, honest, browsable repository: lean live surface; SDD history preserved but quarantined.
- Adopt RPI (Research → Plan → Implement) as the committed, standardized workflow **and coding standards**, as an agent pack in `.claude/rpi-pipeline/`, retiring the SDD agents (too token-heavy, too much generated documentation); docs redesigned around RPI's context model.
- The RPI pipeline as the mandatory way of working was the rule until 2026-12; it is no longer mandatory.
- Article reproducibility explicit and self-contained in one reserved location; explicit "next steps" for readers and would-be contributors.
- License → Apache-2.0; fill governance gaps; write a guide for GitHub-side settings the agent could not do.

**Non-goals of that run**
- No new experiments or benchmarks (frozen data only).
- No source behaviour changes to `relativist-core` / `relativist-cli`, and tests stay green: a hygiene, docs, governance and harness change, not a feature change.
- No git history rewrite (safe reorganization only, design §3.2).
- No `git push` or PR (outward-facing; left to the author, with a guide).
