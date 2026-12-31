---
type: guide
description: "Proposed order for turning CLAUDE.md rules into checks, one PR per line: pure core and direction first, agent hooks last, only after the W2 baseline has a number."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L302-L330" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

This is a proposal, cheapest and most valuable first, one PR per line. Rule numbers refer to the rule-to-check table. Later state is in [agents-md-rules-that-block](../fact/agents-md-rules-that-block.md).

| # | What | Rules | Why here |
|---|---|---|---|
| 1 | S1 and S2: pure core, and direction for `reduction/` and `protocol/` | 11, 12 | one new file, zero hits when written, protects the main design rule |
| 2 | F1: frozen paths, after #52 is merged or moved | 23, 25 | one step; protects evidence that cannot be made again; the rule was already broken once |
| 3 | S4 and S5: `SAFETY` comments, no `anyhow` | 14, 16 | same file as 1, plus one comment to write |
| 4 | L1: no print macros | 15 | one attribute, three local exceptions, no behaviour change |
| 5 | Fix the 3 direction breaks, then S3 | 11 | small core refactor, so it takes the approval lane (design §9) |
| 6 | L2: `unwrap_used`, then `expect_used` | 13 | 23, then about 22 sites; benchmark the 5 in `reduction/` |
| 7 | Correct the documents (contradictions 1, 9, 10, 14, 16) | - | no code, but part of package P2 (W3 plan Task 20): agents are sent to `CODING_STANDARDS.md`, so correcting it is a harness change and waits for the baseline, like `CLAUDE.md` |
| 8 | Decide newtype IDs, derives, clock in the core | 12, 18, 19 | a rule the code does not follow teaches readers to ignore rules |
| 9 | T1: test floor; `--workspace` for clippy | 4, 8 | useful, but review already sees most of it |
| 10 | `kb check --strict` and link check, with K2; promote mutants on the diff | 5, 6, 28 | needs some green weeks first (design §7.10) |
| 11 | Agent hooks: deny edits in frozen paths, turn on pre-push | 10, 24, 25 | harness change: only after the W2 baseline |
