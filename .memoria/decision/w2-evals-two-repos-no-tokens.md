---
type: decision
description: "W2 builds and validates eval groundwork without spending tokens, split between public Relativist and one private repo `andrade-filipe/evals` for all projects (maintainer, 2026-12-18)."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L1-L33" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Goal: everything needed before the first paid run exists and is validated: real product benchmarks, informative mutation and coverage on PRs, the KB builder in report mode, a private eval repo with campaign format, statistics script and ~20 validated tasks.

- Public Relativist gets four PRs to `develop`: benches (E1), mutation (Q4), coverage (Q5), `cargo xtask kb` (K1).
- Private `andrade-filipe/evals` (`shared/` + `relativist/`) gets the Harbor-format tasks (E3, E4, E5) and project-agnostic tooling (E6 campaign, E8 statistics, task validator).
- No agent or model runs; task validation uses only the reference, empty and broken solutions.

Decisions (maintainer, 2026-12-18): one private eval repo for all projects. ADR `docs/adr/0001-kb-graph-adopt-or-build.md` approved (merged in #40): K1 is a thin `xtask`, lychee for links, JSON Schema for frontmatter, tracey grammar. `git tag sdd-archive-2026-12` may exist on GitHub (M0). Parallel tasks must touch disjoint files in separate worktrees; only local cargo work is serialized.

Out of the plan: paid baseline run, E7 smoke runs (spend tokens), E3b growth to ≥30 tasks (afterwards), E2, E9, K2+.

Execution, as the plan requires of agentic workers: implement task by task with the sub-skill `superpowers:subagent-driven-development` or `superpowers:executing-plans`, tracking steps with checkbox (`- [ ]`) syntax.

Stack: Rust 1.96 (pinned), Criterion 0.5 (already a dev-dependency), cargo-mutants 27.1, cargo-llvm-cov, GitHub Actions (SHA-pinned, zizmor clean), Harbor v0.30.0 format (`uvx harbor@0.30.0 lint`, no sandbox run), Python 3.12 via `uv` (exact pins), bash, jq, awk.

References: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.2 (E1, E3–E6, E8), §7.4 (Q4, Q5), §7.6 (K1), §7.6.1 (M0, M1), §8 W2, §3/§3.1 (baselines). KB node format: `docs/kb/_migration/SCHEMA.md` and `docs/kb/README.md` on `feature/kb-sdd-pilot` (PR #45, 26 nodes).
