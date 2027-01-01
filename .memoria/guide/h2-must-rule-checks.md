---
type: guide
description: "H2 turns CLAUDE.md \"must\" rules into CI-only checks, one PR per order; F1 must not fire on the release PR and needs PR #52's archive files merged or moved first."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L353-L390" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
status: deprecated
superseded_by: "../fact/semgrep-rules-block-at-once.md"
---
**Since the switch to `AGENTS.md`:** Most of orders 1 to 4 is in .semgrep/core.yml and .semgrep/crates.yml (pure core, `SAFETY` comments, no `anyhow`, no print macros) and blocks through the `semgrep` step of `./check.sh`, locally and in CI; dependency direction is checked only for `reduction/` and `protocol/`, no frozen-paths check (F1) is visible in this tree, and the written rules are now in AGENTS.md, which CLAUDE.md only imports.

Phase 3 of the W3 plan: work that can merge now. Class A in the plan: CI only (decision 15). Removing a rule from `CLAUDE.md`, correcting `CODING_STANDARDS.md` or adding an agent hook belongs to P2.

- F1 must not run on the `develop` → `main` release PR, which carries three archive files added by #49.
- PR #52, an open draft at plan time, adds two files under `docs/_archive/backlog/`: merge it or move them before F1 lands.
- The maintainer first confirms the release path: `develop` → `main` as in ADR 0002, or `release/x.y.z` as in the setup guide (see F1 in the rules table).
- Follow the rules table (`docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md`), orders 1 to 4, one PR each: pure core and dependency direction (S1, S2); frozen paths (F1); `SAFETY` comments and no `anyhow` (S4, S5); no print macros (L1).
- Later orders (core refactor, `unwrap`, test floor) get their own issues and do not block this wave.

Done when `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .` exits 0 and each new check fails on a seeded bad example (link the red runs).

The plan's contrast with packages that wait for the eval gate is historical: that gate was the rule until 2026-12 and is retired.
