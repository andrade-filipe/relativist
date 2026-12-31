---
type: fact
description: "GitHub merges a pull request into `develop` when `line / check`, `line / guard` and `line / review` pass and auto-merge is on (`gh pr merge <n> --auto --squash`): zero approvals, except on the paths of `.github/CODEOWNERS`, where the maintainer approves."
sources: [{ resource: "docs/MAINTAINER-GITHUB-SETUP.md#4.3" }, { resource: "CONTRIBUTING.md#review" }, { resource: "check.sh" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:44:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `line / check` runs `./check.sh`, the one command that judges, on a developer machine and in CI. It took the place of `ci.yml`, of the shared `rust-ci.yml` and of the pre-push hook. The only local hook is `.githooks/pre-commit`, which runs `./check.sh fmt`.
- `line / guard` is plain code: target branch, size, lost or silenced tests, secrets, and the files that only the maintainer changes.
- `line / review` is a model that did not write the change.
- The logic of the three lives in `andrade-filipe/.github`. `.github/workflows/pr.yml` only calls it.
- Nobody is on the bypass list of `develop`, the maintainer included. A pull request from a fork never merges by itself.
- `main` receives the release pull request (and a `hotfix/*`): one approval, no required check. An administrator can go around it.
- These inform and block nothing: `branch-policy`, mutation testing, coverage, and the slow suites (`./check.sh suite suite-streaming`, on Mondays).
