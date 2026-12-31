---
type: fact
description: "Partly out of date, open the note: Checks on develop block fmt/clippy/tests, branch and title, protection, v1/tags, core purity, direction (`reduction/`, `protocol/`), `SAFETY`, anyhow and println; #91/#99, open on 2026-12-25, are in."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L81-L119" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
**Since the switch to `AGENTS.md`:** The semgrep rules still block, but through `./check.sh` in `line / check`; the `gate` jobs and pre-push hook are gone, `branch-policy` only informs, and `develop` requires `line / check`, `line / guard` and `line / review` with 0 approvals, except the maintainer's on CODEOWNERS paths, and nobody in the bypass list (docs/MAINTAINER-GITHUB-SETUP.md §4.2–4.3, check.sh, .github/CODEOWNERS).

Read against the AGENTS.md of #93 (`f7ea4c1`) on 2026-12-25. #91 and #99 were open that day, so the rows marked with them were **no check** on `develop`. By 2026-12-26 both are in: their rules are in `.semgrep/core.yml` (#91) and `.semgrep/crates.yml` (#99), and the CI job `gate` loads the whole `.semgrep` folder.

| Rule | Check | Limits |
|---|---|---|
| fmt, clippy, lib tests before push | CI `gate / fmt + clippy`, `gate / tests (nextest)`; `pre-push` hook if on | blocks merge; push only with hook |
| Lower layers never import higher | semgrep `direction-reduction`, `direction-protocol` (#91) | blocks; only those two folders; other imports unchecked |
| Core has no async/I/O | semgrep `core-is-pure` (#91) | blocks |
| Branch names, PR into `develop`, Conventional Commit title | `branch-policy.yml`, required check `validate` | blocks |
| Never merge or push to `develop`/`main`, never skip a check | branch protection: 1 approval, 2 required checks (as read on 2026-12-25) | admin can bypass (`enforce_admins` off) |
| `// SAFETY:` on every `unsafe` | semgrep `spec22-r31-no-unsafe-in-spec22-modules` (core); `unsafe-needs-safety-comment` (#99) | blocks |
| `thiserror`, not `anyhow` | semgrep `no-anyhow` (#99) | blocks |
| `tracing`, never `println!` | semgrep `no-print-in-the-library` (#99) | blocks elsewhere in the library; three files left out |
| Frozen v1 branch and `v*` tags | branch lock, `branch-policy.yml`, tag ruleset | admin can bypass tag ruleset |

That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

Follow-up for #93: its "Rules" section, as read on 2026-12-25, says nothing checks `SAFETY`, `anyhow`, `println!`. That was true until #99 merged and is wrong now. #99 landed first (there is no `AGENTS.md` in the tree on 2026-12-26), so #93 is the one that must move those three to the CI-checks sentence.
