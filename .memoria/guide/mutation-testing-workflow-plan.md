---
type: guide
description: "Partly out of date, open the note: Q4 plan: informative cargo-mutants 27.1.0, in-diff on PRs and weekly on `reduction/` + `partition/`, with write permissions only in jobs that never check out PR code."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L80-L108" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The default branch is now `develop`, not `main`, so scheduled and dispatched runs no longer wait for a release (.github/workflows/after.yml, docs/MAINTAINER-GITHUB-SETUP.md), although the header of .github/workflows/mutants.yml still says `main`.

Files: `.github/workflows/mutants.yml`, `.cargo/mutants.toml`, `scripts/mutants-summary.sh`, `scripts/tests/mutants-summary.test.sh` + fixtures.

- Config: `examine_globs` for `reduction/`, `partition/`, `net/`, `merge/` of relativist-core; `additional_cargo_test_args = ["--lib"]`. Confirm the glob root (workspace vs package) with `cargo mutants --list-files -p relativist-core` and paste the file count in the PR body. No test skip needed (the 133 s test was fixed by #39); note the unmutated-baseline time from a local list + baseline run in the PR body.
- `scripts/mutants-summary.sh <mutants.out dir>`: prints Markdown with status (`ok` / `empty` when zero mutants / `error`), caught/missed/unviable/timeout counts, score, missed list; exit 0. Tested with fixtures (empty, all caught, some missed).
- PR trigger (paths `relativist-core/src/**`, `.cargo/mutants.toml`), job `in-diff` (`contents: read` only): full-history checkout, `BASE_REF` from `github.base_ref` via `env:`, `git diff "origin/$BASE_REF...HEAD" > pr.diff`, `cargo mutants --in-diff pr.diff -p relativist-core --no-shuffle -j 2`, `timeout-minutes: 60`, summary to `$GITHUB_STEP_SUMMARY`, upload `mutants.out` + summary.
- Job `comment` (`needs: in-diff`, `pull-requests: write`, `if: github.event.pull_request.head.repo.full_name == github.repository`): downloads the summary artifact, never checks out PR code, upserts one comment marked `<!-- mutants-in-diff -->`.
- `weekly` (`schedule: 0 8 * * 0` + `workflow_dispatch`): `reduction/` + `partition/` only (≈360 mutants, ≈2 h at `-j 2`; spec §3.1), `timeout-minutes: 300`, artifact. Job `issue` (`issues: write`, reads the artifact only) upserts one issue `Mutation survivors (weekly, core)` marked `<!-- mutants-weekly -->`.
- Pitfall: schedule/dispatch run only from the default branch (`main`), so the weekly path is validated at the first release; until then the script's unit test covers its summary logic. State this in the workflow header and PR body.
- Pin with `taiki-e/install-action` (pinned SHA, `tool: cargo-mutants@27.1.0`); `zizmor` clean. PR title: `ci(mutants): informative mutation testing on the diff and weekly on the core (Q4)`.
