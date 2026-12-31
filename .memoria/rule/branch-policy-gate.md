---
type: rule
description: "Partly out of date, open the note: PRs must use a `<type>/<desc>` head branch (or `develop`), a Conventional Commit title and a legal base; `dependabot/*` PRs are exempt from all of it; `branch-policy.yml` (check `validate`) enforces it and must live on both `main` and `develop`."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L83-L146,L147-L201" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:26Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `branch-policy.yml` now informs and does not block (the required checks are `line / check`, `line / guard` and `line / review`), and `agent/issue-N` and `revert-N-...` heads are also accepted (`.github/workflows/branch-policy.yml`, `docs/MAINTAINER-GITHUB-SETUP.md` §4.2–4.3).

`.github/workflows/branch-policy.yml` runs on every PR. A `dependabot/*` head passes at once: the job exits before the naming, base and title checks. For any other head it fails when:
- the head branch is neither `develop` (exempt from naming, as the legitimate head of `develop` -> `main` PRs) nor `<type>/<desc>` (`feature/`, `fix/`, `chore/`, `docs/`, `refactor/`, `test/`, `perf/`, `ci/`, `build/`, `release/`, `hotfix/`);
- a PR targets `main` from anything other than `develop`, `release/*` or `hotfix/*`;
- a PR targets `v1-feature-complete`;
- the PR title is not a Conventional Commit.

- A PR's workflow is read from its **base** branch, so the file must be on both `main` and `develop`.
- Only marking the check **required** turns "fails the check" into "cannot merge".
- A `pre-push` hook or the pre-commit framework (skill `pocock-setup-pre-commit`) may warn on bad branch names, but it is advisory and skippable: never rely on it as the gate.

Check: `.github/workflows/branch-policy.yml`, exists.
