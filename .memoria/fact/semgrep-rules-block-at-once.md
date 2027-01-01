---
type: fact
description: "Partly out of date, open the note: A rule added to .semgrep/ blocks immediately (shared workflow runs it with --error inside the required check), despite design §7.10 starting gates informative."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L10-L35" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A new rule still blocks at once, but it is `./check.sh`'s `semgrep` step, run in `line / check`, that runs `.semgrep/` with `--error`, not the shared `rust-ci.yml`, and the harness no longer waits for the W2 baseline (check.sh, docs/current-phase.md).

The shared workflow runs `.semgrep/` with `--error` (`rust-ci.yml:174`) inside the required check. The design (§7.10) says a new gate starts informative.
- The page proposed blocking from day one only where the violation count is zero today, or becomes zero in the same PR.
- Gates of the repository (CI steps, semgrep rules, clippy lints) differ from the harness (hooks, `.claude/`, `CLAUDE.md`, `AGENTS.md`). Harness waits for the W2 baseline; the design puts H2 in W3.
- Whether repository gates may land before the baseline was left to the maintainer (decision 15, default yes), as was blocking vs informative (decision 7), both in `docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`.
- That plan records both answers, dated 2026-12-25: a new check blocks at once, `kb check` included (decision 7, line 134), and repository gates may land before the baseline (decision 15, lines 142 and 154).
