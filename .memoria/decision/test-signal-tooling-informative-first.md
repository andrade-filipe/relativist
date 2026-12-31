---
type: decision
description: "Partly out of date, open the note: nextest with JUnit runs in the CI gate; diff mutation and llvm-cov coverage run as informative; coverage may later ratchet at a 0.5 pp drop, with no paid service."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L278-L297" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Library tests run under nextest through `./check.sh`, called from `.github/workflows/pr.yml`, with no `ci.yml`, `rust-ci.yml` or JUnit upload, and scheduled workflows now run from the default branch `develop`, not `main` (`check.sh`, `docs/MAINTAINER-GITHUB-SETUP.md` §4.4).

Test runner, mutation and coverage (Q3–Q5), planned in the design of 2026-12-17. All three are in place now; only the coverage ratchet is still to come.

- **Q3** (agent): planned as `cargo nextest` ≥ 0.9.150 in `rust-ci.yml`, JUnit upload. In place: `.github/workflows/ci.yml` calls the shared `rust-ci.yml`, which runs the library tests under nextest and uploads JUnit. Keep `cargo test --doc`: nextest does not run doctests. Done: CI shows JUnit results.
- **Q4** (approval): `cargo mutants --in-diff` on PRs, **informative**, planned with core modules first (needs Q0 or skipping the slow test), a full core run weekly, and missed mutants becoming issues. In place in `.github/workflows/mutants.yml`: the PR run mutates the changed lines and comments the report; the weekly run covers `reduction/` and `partition/` only (`net/` and `merge/` would push the job past GitHub's 6 h limit) and keeps one open issue with the survivors. The schedule only runs from `main`, so the weekly path is first exercised at the first release that carries the file. Done: a PR weakening an assertion in `reduction/` gets a comment naming the surviving mutant. `--in-diff` selects only mutants on changed lines of the code under test, so that PR must also touch the code the assertion guards; a tests-only PR reports `empty`.
- **Q5** (agent): `cargo llvm-cov`, informative first (PR comment with the delta). In place in `.github/workflows/coverage.yml`. Still future: promotion to a ratchet (fail on a drop > 0.5 pp) after a few green weeks. Done: CI comments the delta.
