---
type: fact
description: "The rules-to-checks proposal ran no semgrep rule or clippy attribute, did not run F1 as written, and could not explain the 690 test floor (681 at the tag, 702 at v1 head)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L302-L330" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:05:34Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- No semgrep rule or clippy attribute was executed. The regular expressions were run in Python, or with `git grep`, on the real files.
- F1 as written was not run; only its path filter, on PRs #49 and #45.
- That `xtask` is not linted in CI comes from reading `Cargo.toml` and the workflow, not from a run.
- The origin of the number 690 is unknown: counting test attributes gives 681 at the tag and 702 at the head of the v1 branch; the suite was not run.
- The "~90 `run_grid` tests" of `CLAUDE.md:15`: in the CI report 40 tests have `run_grid` in their name; others may use it without saying so.
