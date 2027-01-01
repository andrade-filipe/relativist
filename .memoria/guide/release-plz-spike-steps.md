---
type: guide
description: "Partly out of date, open the note: Spike S0–S8 must first prove the ruleset and checks are enforced; exit needs S0–S6 to pass and S7–S8 written down."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L112-L143,L144-L179" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The `Check, Lint, Test, Build` check that S4 expects is gone: the check is `./check.sh` under `line / check`, and `main` requires one approval with no status checks (`docs/MAINTAINER-GITHUB-SETUP.md` §4.3–4.3a).

**Exit:** S0 and S1–S6 pass; S7 and S8 are written down.

| Step | Action | Done when |
|---|---|---|
| S0 | As the machine account, push a tag from the sandbox clone (`git tag v9.9.9 && git push origin v9.9.9`) and open a PR with a failing check | Tag push rejected and red PR cannot merge. Otherwise stop: S4 and S5 would be vacuous |
| S1 | Add `release-plz.toml` and `.github/workflows/release-plz.yml` with both jobs, actions pinned by SHA, `persist-credentials: false`, `if: github.repository_owner == 'andrade-filipe'`. Trial locally first in a throwaway checkout with tags fetched (`git_only` needs them, else it sees an initial release): `release-plz update --config release-plz.toml` | Prints a version and edits `CHANGELOG.md` and `Cargo.toml` (so it is not a dry run); `zizmor .github/workflows` clean |
| S2 | Check the token can be created at all; machine account makes the PAT, stored as a sandbox secret, used in both jobs | Release PR and bump commit authored by the machine account; expiry in the maintainer's calendar; record which scope worked |
| S3 | Push a `feat:` and a `fix:` commit to sandbox `develop`, merge into `main` | A `release/<timestamp>` PR opens into `main` |
| S4 | Inspect the PR | `branch-policy` (including the Conventional-Commit title rule; release-plz's default title is not verified, `pr_name` may be needed) and `Check, Lint, Test, Build` pass with no admin bypass (F6, F8); `Cargo.toml` and `Cargo.lock` of both crates carry one new version; `CHANGELOG.md` has one new section, old text intact |
| S5 | Maintainer account merges the PR, no bypass. Expect the ruleset to reject the machine account's tag push. Apply options (a), (b), (c) in turn, and (d) if the maintainer wants (needs a throwaway App), first re-enabling only `release.yml` (`gh workflow enable release.yml -R andrade-filipe/relativist-release-sandbox`; `docker.yml` stays off), then re-run the release job | Tag `vX.Y.Z` exists under at least one option, **no** GitHub release from release-plz, `release.yml` is triggered by the tag and finishes (F8: token must not be `GITHUB_TOKEN`); notes say which options worked and what each weakens |
| S6 | Re-run the release job on the merged commit | No new tag or PR (idempotent) |
| S7 | Run `release-pr` with `develop` checked out | Record whether the PR targets `develop` (F6); decides open question 2 |
| S8 | Repeat S3 with squash and with rebase merges into `main` | Record per-commit entries or one entry; decides open question 1 |

If S4 fails on `version.workspace` (cannot bump the workspace version), try `version_group` (in the config docs) before a small `[workspace.package]` bump script, and say so in the report. The `[[package]]` blocks for the shared tag and root changelog (`changelog_path`, direction of `changelog_include`) are to be found in S1; the ADR does not fix them.
