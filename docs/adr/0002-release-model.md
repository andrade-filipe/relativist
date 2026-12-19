---
status: proposed
date: 2026-12-18
decision-makers: maintainer (Filipe Andrade)
consulted: none (agent-written design; the maintainer reviews before status becomes accepted)
informed: contributors, via this PR
---

# Release model: release-plz on `main`, tags and changelog only (design; build is W6)

## Context and Problem Statement

The professional-standard design (`docs/superpowers/specs/2026-12-17-padrao-profissional-design.md`, slice C4
and §7.0) asks that release automation fit the existing GitFlow-lite model (`feature/*` → `develop` → `main`
via `release/*` or `hotfix/*`, enforced by `branch-policy.yml`) and be decided in W1, built in W6. Today:

- `release.yml` runs on a pushed tag `v*`, builds Linux and Windows binaries plus a `.deb`, writes release notes
  from `git log` and creates the GitHub release. Nothing bumps versions, writes the changelog or creates the tag;
  that is manual.
- `CHANGELOG.md` has entries only for `v0.20.0-pre.1` and `v0.10.1`. Tags `v0.20.0`, `v0.21.0`, `v0.22.0` and
  `v0.23.0` exist and have no entry (checked 2026-12-18 with `git tag -l` against the `## [` headings).
- The tags `v0.20.0`..`v0.22.0` point at commits whose `Cargo.toml` still says `0.20.0-pre`; `v0.23.0` says
  `0.23.0`. `gh release list` shows no GitHub release for `v0.22.0`. The changelog calls the first v2 release
  `v0.20.0-pre.1` but the tag is `v0.20.0-pre`.
- Workspace of two crates sharing `version.workspace = true`; `relativist-cli` has `publish = false`,
  `relativist-core` has no `publish` key.
- `main` requires linear history and the checks `Check, Lint, Test, Build` and `validate`; a tag ruleset
  protects `v*` (create, delete, update, force-push) with a bypass only for the repository admin role.

Constraints already decided by the maintainer, not reopened here: crates.io publishing is **not decided**
(question returns in W6, slice C7); the account stays personal (no organization, no merge queue); the branch
model stays GitFlow-lite; the agent identity is a **machine account** (decision D2, 2026-12-18), so the release
token belongs to it and the maintainer reviews and merges without an admin bypass.

## Decision Drivers

- Adopt mature open source; do not write release tooling.
- Fit GitFlow-lite and `branch-policy`: a release PR must be a legal PR into `main`.
- No dependence on crates.io until C7 is decided.
- The release PR must run CI like any other PR, with no admin bypass.
- Least privilege and pinned Actions (design Global Constraints); keep `release.yml` working until C5 (dist).

## Considered Options

1. **release-plz** (`release-plz/release-plz`, Apache-2.0 per the GitHub API, default branch `main`, last push
   2026-12-14). Opens a release PR (version bump + changelog), then tags on merge. Conventional Commits are
   already enforced on PR titles by `branch-policy`.
2. **git-cliff alone** (the changelog engine release-plz embeds as a library, so it is not an alternative for
   versioning): would still need our own bump and tag scripts. Rejected: builds what option 1 gives.
3. **Keep manual tagging** and only backfill the changelog. Rejected: this is the current gap.
4. **Tag-driven only, no PR** (a release-plz mode or a script that commits to `main`): bypasses review and the
   required checks. Rejected.

## Decision Outcome

**Adopt release-plz, run on `main`, tags and changelog only.** Configuration (in `release-plz.toml`, W6):

```toml
[workspace]
git_only = true                  # versions from git tags; nothing is on a registry
git_tag_name = "v{{ version }}"  # keeps the v0.23.0 tag style and the release.yml trigger
git_release_enable = false       # release.yml still creates the GitHub release until C5
pr_branch_prefix = "release/"    # legal head for a PR into main (branch-policy rule 2)
pr_labels = ["release"]
release_always = false           # release only when the release PR is merged
semver_check = false             # no cargo-semver-checks gate until C7
```

and the existing `publish = false` stays in `Cargo.toml`. This refines C4: the docs say `publish = false` in
`release-plz.toml` still makes release-plz query the cargo registry for the latest release, and `git_only`
is the documented way to read versions from tags. The two crates share one version and one tag: one `[[package]]`
carries the root `CHANGELOG.md` (`changelog_include = ["relativist-core"]`), the other has tag, release and
changelog disabled. Whether that works with `version.workspace = true` is a spike question (below).

Flow: feature PRs squash into `develop` (unchanged) → a `develop` → `main` PR → the push to `main` makes
release-plz open a `release/<timestamp>` PR into `main` → the maintainer merges it → release-plz tags `vX.Y.Z`
→ `release.yml` builds and publishes (unchanged) → the bump commit is synced back to `develop` (open question 2).

### Facts (access date 2026-12-18 for all; "repo @ b4c3522" = `release-plz/release-plz` main, 2026-12-14)

| # | Fact | Source |
|---|---|---|
| F1 | `pr_branch_prefix` default is `release-plz-`; only PRs whose branch starts with it are managed; the branch name is prefix plus a timestamp (example `release-plz-2024-04-03T21-57-37Z`). Changing it needs the old PR closed first. | https://release-plz.dev/docs/config ; https://release-plz.dev/docs/usage/release-pr |
| F2 | `publish = false`: no `cargo publish`, tags still created, but the registry is still used to find the latest release. `git_only = true` reads versions from git tags (no tag found = initial release) and tags packages with `publish = false`. `git_only` with `publish = true` is an error. | https://release-plz.dev/docs/config |
| F3 | `git_release_enable` default `true` (GitHub release for the tag); `git_tag_enable` default `true`; `git_tag_name` default `{{ package }}-v{{ version }}` for several public packages, `v{{ version }}` for one. | https://release-plz.dev/docs/config |
| F4 | `release_always = false` releases only when the release PR is merged (GitHub only). Default `true` releases on every run. The config prose names the `release-plz-` branch, but the source matches the configured prefix (`command/release.rs`, repo @ b4c3522); S5 checks that merging `release/<ts>` releases. | https://release-plz.dev/docs/config |
| F5 | The changelog is generated with git-cliff as a library, default Keep a Changelog format, customised by `[changelog]`. It assumes Conventional Commits: `fix:` patch, `feat:` minor, `!` major; non-conforming commits give a patch bump and land under `### Other`. | https://release-plz.dev/docs/changelog/format ; https://release-plz.dev/docs/faq |
| F6 | The docs say the release PR targets the repository default branch (`base_branch` "is the default branch of the repository"). The source sets the PR base to the branch checked out when it starts (`original_branch`, `git_cmd/src/lib.rs`, `release_pr/mod.rs`, repo @ b4c3522). The docs and source differ; a non-default base branch is **not verified**. The docs never mention GitFlow or `develop`. | https://release-plz.dev/docs/usage/release-pr ; https://github.com/release-plz/release-plz |
| F7 | The `release` job needs `contents: write` + `pull-requests: read`; the `release-pr` job `contents: write` + `pull-requests: write`; the repo setting "Allow GitHub Actions to create and approve pull requests" must be on; `fetch-depth: 0`; trigger is a push to `main`. | https://release-plz.dev/docs/github/quickstart |
| F8 | PRs and tags created with `GITHUB_TOKEN` do not trigger other workflows, so CI on the release PR and `on: push: tags` workflows do not run. Fixes: a PAT (fine-grained: Contents and Pull requests read+write on the one repo) or a GitHub App. The PAT owner becomes the PR author, and the page suggests a machine user for that. **Chosen under D2: a classic PAT of the machine account, scope `public_repo` (this repo is public).** A fine-grained token is not possible here: GitHub says each one is limited to resources owned by a single user or organization and lists "contribute to repositories where the user is an outside or repository collaborator" as unsupported, and the machine account is only a collaborator on a repo owned by the maintainer. That `public_repo` alone suffices for branch, PR and tag operations is not verified (the page names no such scope; S2 tests it, with `repo` as the fallback). A GitHub App stays as an alternative the maintainer could reopen; it would author the release PRs in place of the machine account. | https://release-plz.dev/docs/github/token ; https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/managing-your-personal-access-tokens |
| F11 | GitHub documents rulesets bypass actors as: repository admins, users with the maintain or write role (or custom roles based on write), teams, GitHub Apps, Dependabot; individual users are not a separate category. A personal-account repository has one owner plus collaborators who can push (write); the page lists no maintain or admin level for collaborators. | https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository ; https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-user-account-settings/permission-levels-for-a-personal-account-repository |
| F9 | The changelog header is parsed from `# Changelog` up to `## [Unreleased]` (or the first `##`); the current file starts that way. How a populated `[Unreleased]` body is treated is **not verified**. | repo @ b4c3522, `crates/release_plz_core/src/changelog_parser.rs` |
| F10 | `release-plz release` checks out the latest commit of the merged release PR before releasing when the merge strategy keeps it (merge commit, rebase); with squash it releases the latest commit of `main`. | repo @ b4c3522, `website/docs/usage/release.md` |

**Known conflict (tag ruleset).** The `v*` tag ruleset has a `creation` rule bypassed only by the admin role
(read from the API 2026-12-18). The machine account is a collaborator with write access (F11), not an admin, so
release-plz's tag push with its PAT is expected to be rejected. We do not propose an admin PAT: that defeats D2.
Options, to be chosen by the maintainer after S5 (open question 3):
(a) add the **write** role as a bypass actor of that ruleset (F11 lists it as eligible; whether the personal-repo
UI and API accept it is not verified; it also lets any writer create, move or delete `v*` tags);
(b) drop `creation` from the ruleset and keep `deletion`, `update`, `non_fast_forward` (tags stay immutable,
creation is open to writers; weaker: a stray `v*` tag would trigger `release.yml`);
(c) the maintainer pushes the tag (a local `git tag` plus push after merging the release PR) while release-plz
only opens the PR; this loses the automation of the tag but keeps the ruleset unchanged. Not verified: any
route where release-plz itself creates the tag under the maintainer's identity without a stored admin secret.
(d) Reopening an App for release only: Apps are eligible bypass actors (F11), so it would create the tag without
giving every writer bypass, which ranks it above (a); it would reopen part of D2 and is the maintainer's call.

Not verified: how 0.x breaking changes bump (docs give the `features_always_increment_minor` option and say
`0.x.y` to `0.x.(y+1)` is the Cargo-correct feature bump, so a `feat:` is a patch here by default).

## Spike plan (W6, on a sandbox repo; nothing is built in W1)

Sandbox: a **public** copy `andrade-filipe/relativist-release-sandbox` made from `main` with all tags and `develop`
so no real tag, release or `develop` change is touched. Order, in a clone of the real repo with the sandbox as
a new remote (not `--mirror`: it would send `refs/pull/*`, which GitHub rejects): `gh repo create
andrade-filipe/relativist-release-sandbox --public`; push the two branches S3 needs, `main` first so it becomes
the default (`git push sandbox origin/main:refs/heads/main origin/develop:refs/heads/develop`), and confirm
`gh repo view andrade-filipe/relativist-release-sandbox --json defaultBranchRef` says `main` (if it does not, run
`gh repo edit andrade-filipe/relativist-release-sandbox --default-branch main` and check again; `ci.yml` runs on
pushes to `main` and `develop`, and scheduled workflows start; both are free on a public repo); then disable
every workflow triggered by tags, found with `grep -n -A3 '^on:' .github/workflows/*.yml` (today `release.yml` and
`docker.yml`), with `gh workflow disable <file> -R andrade-filipe/relativist-release-sandbox`; only then
`git push sandbox --tags`. `docker.yml` hard-codes `ghcr.io/andrade-filipe/relativist:<tag>` and `:latest`, so a
sandbox tag would overwrite the real image; it stays disabled through S5. Then recreate the `v*` tag ruleset there (rulesets are not copied, and a `creation`
rule would block the tag push). Public on purpose: the real repository is public, Actions are free there, and rulesets and
required checks are enforced on it; on a private repo of a free personal account that enforcement is **not verified**
(GitHub's plans page is silent on it), so a private sandbox could pass S4 and S5 vacuously. The sandbox gets the same
`branch-policy.yml`, required checks and `v*` tag ruleset, and the machine account (D2) is added as a collaborator
with write access. Needs `release-plz` pinned to one version (recorded in the spike notes).

**Every S step targets the sandbox, never the real repository.** The setup clone above has `origin` = the real
repository, so S0-S8 run in a **fresh clone of the sandbox** (`gh repo clone andrade-filipe/relativist-release-sandbox`,
where `origin` is the sandbox), and every `gh` command carries `-R andrade-filipe/relativist-release-sandbox`.

| Step | Command / action | Done when |
|---|---|---|
| S0 | Prove enforcement before anything counts: as the machine account push a tag from the sandbox clone (`git tag v9.9.9 && git push origin v9.9.9`, `origin` = the sandbox) and open a PR with a failing check | the tag push is rejected by the ruleset and the red PR cannot merge; if not, stop: S4 and S5 would be vacuous |
| S1 | Add `release-plz.toml` (above) and `.github/workflows/release-plz.yml` with both jobs, actions pinned by SHA, `persist-credentials: false`, `if: github.repository_owner == 'andrade-filipe'`. Local trial first, in a throwaway checkout with the tags fetched (`git_only` needs them; without tags it sees an initial release): `release-plz update --config release-plz.toml` | the command prints a version and edits `CHANGELOG.md` and `Cargo.toml` (so it is not a dry run); `zizmor .github/workflows` is clean |
| S2 | Token (first check the token can be created at all): the machine account creates a **classic** PAT with scope `public_repo` only (fall back to `repo` if S3-S5 show `public_repo` is not enough, as in F8), expiry 90 days, and it must not have `workflow`, `admin:*` or `delete_repo`; store it as a sandbox secret; use it in both jobs. It needs only: push the `release/*` branch and the bump commit, open and update the PR, create the tag (blocked by the ruleset, see above), read PRs. The broad scope is acceptable because the account holds no other access than the repositories the maintainer invites it to, has no admin role anywhere, and the secret is exposed only to the two release-plz jobs | the release PR and the bump commit are authored by the machine account; the token is listed with its expiry in the maintainer's calendar; if a tag, branch or PR step is refused with `public_repo`, retry with `repo` and record which scope worked |
| S3 | Push a `feat:` and a `fix:` commit to the sandbox `develop`, merge `develop` into `main` | a PR named `release/<timestamp>` opens into `main` |
| S4 | Inspect the PR | `branch-policy` (including the Conventional-Commit title rule; release-plz's default title is not verified, `pr_name` may be needed) and `Check, Lint, Test, Build` run on it and pass with no admin bypass (F6, F8); `Cargo.toml` and `Cargo.lock` of both crates carry one new version; `CHANGELOG.md` has one new section and the old text intact |
| S5 | Merge the release PR (the maintainer account, no bypass). Expect the machine account's tag push to be rejected by the ruleset (known conflict); then apply each of options (a), (b), (c) in turn, and (d) if the maintainer wants it tested (it needs a throwaway App on the sandbox), re-enabling only `release.yml` first (`gh workflow enable release.yml -R andrade-filipe/relativist-release-sandbox`; `docker.yml` stays disabled) and re-running the release job | tag `vX.Y.Z` exists under at least one option, **no** GitHub release from release-plz, `release.yml` is triggered by the tag and finishes (F8: token must not be `GITHUB_TOKEN`); notes say which options worked and what each one weakens |
| S6 | Re-run the release job on the merged commit | no new tag, no new PR (idempotent) |
| S7 | Try the alternative base: run `release-pr` with `develop` checked out | record whether the PR targets `develop` (F6); this decides open question 2 |
| S8 | Repeat S3 with a squash and with a rebase merge of `develop` into `main` | the notes list per-commit entries or one entry; record which; this decides open question 1 |

Exit: S0 and S1–S6 pass; S7 and S8 are written down. If S4 fails on `version.workspace` (cannot bump the workspace
version), try `version_group` (documented in the config page) before a small `[workspace.package]` bump script,
and say so in the report. The `[[package]]` blocks for the shared tag and root changelog (`changelog_path`,
direction of `changelog_include`) are to be found in S1; the ADR does not fix them.

## Changelog backfill plan

Hand-written, in a single PR (W6, before the first release-plz run), from `git log` per tag range; release-plz only
generates what comes after. Style follows the existing condensed entries, one section per tag, newest first, with
compare links at the bottom like `[v0.10.1]`. Facts measured 2026-12-18:

| Section | Range | Commits | First-parent | Content to summarise |
|---|---|---|---|---|
| `v0.23.0` (2026-06-26) | `v0.22.0..v0.23.0` | 48 | 26 | Apache-2.0 relicense, RPI workflow, governance files, dependency bumps (move the current `[Unreleased]` "Open-source launch readiness" text here; `v0.23.0:CHANGELOG.md` already contains it) |
| `v0.22.0` (2026-05-18) | `v0.21.0..v0.22.0` | 11 | 11 | D-017 distributed Horner demo and fixes |
| `v0.21.0` (2026-05-16) | `v0.20.0..v0.21.0` | 10 | 10 | D-016 Horner demo full dataset, BUG-001..003 |
| `v0.20.0` (2026-05-15) | `v0.20.0-pre..v0.20.0` | 52 | 3 | D-014 stress curve, D-015 Horner codec (the current `[Unreleased]` "Added (D-014)" block, duplicated heading, goes here) |
| `v0.11.0` (2026-04-13) | `v0.10.1..v0.11.0` | 2 | 2 | Worker Daemon Mode (GitHub release title); also missing from the changelog |

Steps: (1) `git log --first-parent --format='%h %ad %s' --date=short <range>` per row, read the bodies of merge commits;
(2) write the four sections, state facts only (no claim not in a commit); (3) leave `## [Unreleased]` empty
(F9) and fix the header text that says "condensed per release"; (4) fix the `v0.20.0-pre.1` naming note: the tag is
`v0.20.0-pre`, keep the heading and add one line saying so; (5) add the `v0.11.0` section and the compare links (the done-criterion below covers steps 2 to 6);
(6) note `v0.22.0` has a tag but no GitHub release and `v0.20.0`..`v0.22.0` carry `0.20.0-pre` in `Cargo.toml`
(history is not rewritten; tags are protected). Done when `rg '^## \[v0\.2[0-3]' CHANGELOG.md` shows the four
sections in order, the file starts with `# Changelog` and `## [Unreleased]`, and `release-plz update` in the sandbox
adds its section above the backfill without touching it.

## Consequences

- Good: version, changelog and tag come from one PR the maintainer reviews; Conventional Commits, already enforced,
  become the source; `release.yml` stays until dist replaces it (C5), and the first release-plz tag still triggers it.
- Good: nothing changes in `Cargo.toml` of the shipped crates; no crates.io decision is forced.
- Cost: a token beyond `GITHUB_TOKEN` is required for CI on the release PR and for the tag-triggered build (F8):
  a classic PAT (`public_repo`) of the machine account (D2), stored as a repo secret, author of the release PRs and
  bump commits, rotated every 90 days (GitHub strongly recommends an expiry; infinite lifetimes are allowed
  otherwise). Classic scopes are broader than release-plz needs and cannot be limited to one repository (the cost
  of using a collaborator account). The maintainer reviews and merges the PRs like any PR; no admin PAT is stored.
- Cost: release-plz is built for a single trunk. Our `main`-only PR means the bump commit is not on `develop`; a
  back-sync PR (head `chore/...` or `release/...`, because `branch-policy` rejects `main` as a head) is needed each
  release unless S7 shows `develop` works as a base.
- Risk: `main` has required linear history. Merge commits are not possible, so `develop` → `main` is squash or
  rebase (the last such PR, #28 on 2026-06-26, was a merge commit; how it passes today is not verified). Squash
  collapses a whole release into one changelog entry; rebase keeps entries but rewrites SHAs.
- Risk: the `v*` tag ruleset bypasses only the admin role, so the machine account cannot create release tags as
  things stand (known conflict, options (a) to (c) above); until the maintainer chooses, W6 cannot be fully automatic.
- Risk: release-plz default for 0.x `feat:` is a patch bump; surprising for readers of the changelog.

## Open questions for the maintainer

1. **Merge method of `develop` → `main`** under required linear history: rebase (per-commit changelog, SHAs differ),
   squash (one entry per release), or allow merge commits for this one PR type? Spike S8 gives the evidence.
2. **Where the version bump lands**: `main` (design as written, plus a back-sync PR) or `develop` (release-plz
   checked out on `develop`, so the bump travels to `main` with the next promotion; needs F6 confirmed in S7)?
3. **Tag creation vs the `v*` ruleset**: (a) add the write role as a bypass actor, (b) drop only `creation` from
   the ruleset, (c) the maintainer pushes the tag himself, or (d) reopen a GitHub App for release only; S5 records
   what works. Also: should the release PAT
   belong to the same machine account as the agents, or to a second one used only for releases?
4. **0.x feature bumps**: keep patch-for-feature (Cargo-correct) or set `features_always_increment_minor = true`?
5. **`relativist-core` has no `publish = false`**: add it in `Cargo.toml` now or leave until C7?
6. **When to start the backfill PR**: before the spike (so S4 can check it) or with C5?

## More Information

- Design: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.0, C4, C5, C7, W6, §12.
- release-plz docs (accessed 2026-12-18): https://release-plz.dev/docs/config ,
  https://release-plz.dev/docs/github/quickstart , https://release-plz.dev/docs/github/token ,
  https://release-plz.dev/docs/usage/release-pr , https://release-plz.dev/docs/changelog/format ,
  https://release-plz.dev/docs/faq ; source https://github.com/release-plz/release-plz (cloned at b4c3522).
- git-cliff (used by release-plz as a library): https://git-cliff.org (not read in this pass beyond release-plz's own
  description of it).
- Repo facts: `git tag -l`, `gh release list`, `gh api repos/andrade-filipe/relativist/rulesets` and branch
  protection, all read 2026-12-18.
