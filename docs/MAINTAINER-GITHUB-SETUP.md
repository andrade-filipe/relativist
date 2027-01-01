---
title: Maintainer GitHub Setup Guide
summary: GitHub-side settings of the repo — the three required checks on develop, the approval on main, About sidebar, security, releases.
keywords: [maintainer, github, gitflow-lite, branch protection, ruleset, required status checks, codeowners, branch-policy, default branch, gh cli, social preview, license, apache-2.0, dependabot, announce]
modules: []
specs: []
audience: [contributor]
status: guide
updated: 2026-12-30
---

# Maintainer guide — GitHub setup & enforcing GitFlow-lite

Everything in this repo (license, governance, docs, CI, reproducibility, branch
model) is in place. This file lists the steps that **must be done in the GitHub web
UI or with `gh`** — they can't be committed from the codebase. The headline is
**§4: how to *enforce* the GitFlow-lite workflow** so future contributors can't
bypass it.

Repository: `github.com/andrade-filipe/relativist`. Most settings are under
**Settings** (gear) unless noted. Commands assume the [`gh` CLI](https://cli.github.com/)
is authenticated (`gh auth login`).

---

## 0. Current state

Already done and pushed: the Apache-2.0 relicense, the docs regeneration, and the
**GitFlow-lite branch model** —

- **`develop`** — active integration branch, and the default one (was `v2-development`).
- **`main`** — production/release.
- **`v1-feature-complete`** — frozen v1 archive (tag `v0.10.0-bench`).

The steps below are GitHub-side settings.

## 1. Repository "About" sidebar

**Main repo page → ⚙ next to "About":**

- **Description:** e.g. *"Distributed Interaction Combinator reducer for Grid
  Computing — Rust, formally specified, deterministic via strong confluence."*
- **Website:** link to the published article / your page, if any.
- **Topics:** `rust`, `interaction-combinators`, `interaction-nets`,
  `distributed-systems`, `grid-computing`, `graph-rewriting`, `lambda-calculus`,
  `confluence`, `bsp`, `research`.

```bash
gh repo edit --description "Distributed Interaction Combinator reducer for Grid Computing (Rust)" \
  --add-topic rust --add-topic interaction-combinators --add-topic distributed-systems \
  --add-topic grid-computing --add-topic graph-rewriting --add-topic research
```

## 2. Social preview image

**Settings → General → Social preview.** Upload a 1280×640 PNG (the architecture
diagram or a title card) — what renders when the repo link is shared.

## 3. License detection

Confirm the repo sidebar shows **"Apache-2.0"** (GitHub auto-detects `LICENSE`).

## 4. Enforce GitFlow-lite (the important part)

Documentation *guides* the workflow; **branch protection + required checks are what
actually block a contributor from bypassing it.** Three layers, all server-side:

### 4.1 What the model is

```
feature/*, fix/*, …  ──PR──▶  develop  ──PR (release/*)──▶  main  ──tag──▶ release
hotfix/*  ───────────────────PR──────────────────────────▶  main
```

- Contributors branch from `develop`, PR **into `develop`**.
- Only `develop`, `release/*`, or `hotfix/*` may PR **into `main`**.
- `v1-feature-complete` is frozen — no PRs.

### 4.2 Naming (informs, does not block)

`.github/workflows/branch-policy.yml` runs on every PR and **fails** when:
- the head branch isn't named `<type>/<desc>` (feature/, fix/, chore/, docs/,
  refactor/, test/, perf/, ci/, build/, release/, hotfix/), or one of the bot
  branches (`dependabot/*`, `agent/issue-N`, `revert-N-...`);
- a PR targets `main` from anything other than `develop` / `release/*` / `hotfix/*`;
- a PR targets `v1-feature-complete`;
- the PR title isn't a Conventional Commit.

### 4.3 `develop`: three checks, and GitHub merges

**Settings → Rules → Rulesets → `line`**, on the default branch, with nobody in the
bypass list, the maintainer included:

- ✅ **Require a pull request**, with **0 approvals**: a PR enters by itself when the
  three checks are green and somebody turned auto-merge on.
- ✅ **Require review from Code Owners.** `.github/CODEOWNERS` lists only what judges
  the changes (`.github/`, `check.sh`, `.claude/`, `AGENTS.md`…). There, and only
  there, the maintainer approves. A code owner cannot approve their own PR, so these
  come from the machine account.
- ✅ **Require status checks**, tied to GitHub Actions: `line / check` (runs
  `./check.sh`), `line / guard` (plain code) and `line / review` (a model that did not
  write the change). Do NOT require `extended-tests` or `branch-policy`.
- ✅ **Squash only**; ✅ **Block force pushes**; ✅ **Restrict deletions.**

The logic of the checks lives in
[`andrade-filipe/.github`](https://github.com/andrade-filipe/.github); the workflows
here only call it. The older classic protection of `develop` must stay off: it asks
for one approval on every PR and for a check that no longer exists, and GitHub adds
the two together.

### 4.3a `main`: one approval and the tests

`main` receives only the release PR, and it keeps the classic protection of
2026-06-26: a PR with **1 approval** of its most recent push, linear history, no force
push, no deletion. "Enforce for admins" is off, so the maintainer can merge their own
release PR. The one required check is **`line / check`**, which runs on every PR,
whatever the target:

```bash
gh api -X PATCH repos/andrade-filipe/relativist/branches/main/protection/required_status_checks --input - <<'JSON'
{ "strict": false, "checks": [ { "context": "line / check", "app_id": 15368 } ] }
JSON
```

`line / guard` and `line / review` judge only what goes into the default branch. On a
release PR they are red and they do not count.

### 4.3b Frozen archive + release tags

```bash
# v1-feature-complete is read-only (the frozen v0.10.0-bench snapshot):
gh api -X PUT repos/andrade-filipe/relativist/branches/v1-feature-complete/protection --input - <<'JSON'
{ "required_status_checks": null, "enforce_admins": true, "required_pull_request_reviews": null,
  "restrictions": null, "lock_branch": true, "allow_force_pushes": false, "allow_deletions": false }
JSON

# Release tags `v*` — only the admin may create/update/delete them, so only the
# maintainer can trigger release.yml / docker.yml (tag ruleset, admin bypass only):
gh api -X POST repos/andrade-filipe/relativist/rulesets --input - <<'JSON'
{ "name": "Protect release tags (v*)", "target": "tag", "enforcement": "active",
  "bypass_actors": [ { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" } ],
  "conditions": { "ref_name": { "include": ["refs/tags/v*"], "exclude": [] } },
  "rules": [ {"type":"creation"}, {"type":"deletion"}, {"type":"update"}, {"type":"non_fast_forward"} ] }
JSON
```

### 4.4 Default branch

**`develop`** is the default. GitHub reads schedules, issue triggers and issue forms
only from the default branch, "Closes #N" only closes an issue there, and new PRs aim
at it. The price: the repo homepage renders the README of `develop`.

### 4.5 Local hook (optional)

`.githooks/pre-commit` checks the formatting. It is advisory: the required checks are
what counts.

## 5. Workflows

See [`docs/TESTING.md`](TESTING.md) for the test tiers.

| Workflow | Trigger | Required? |
|---|---|---|
| `pr.yml` | PR | ✅ **yes** — `line / check`, `line / guard`, `line / review` |
| `after.yml` | push to `develop` | no — runs the check again after a merge and opens the revert if the merge broke it |
| `author.yml` | the label `agent-ready` on an issue | no — an agent writes the PR |
| `approved.yml` | an approval | no — runs the guard again |
| `tasks.yml` | schedule, label, after a merge | no — the automations in `automations/` |
| `stale.yml` | daily | no — labels what waited 14 days for the maintainer; it closes nothing |
| `branch-policy.yml` | PR | no — naming |
| `mutants.yml`, `coverage.yml` | PR | no — they inform the reviewer |
| `release.yml` | tag `v*` | no — builds binaries/.deb + Release |
| `docker.yml` | tag `v*` | no — publishes GHCR image |
| `extended-tests.yml` | weekly + manual | ❌ **do NOT mark required** (slow optional integration suite) |

To stop every agent at once: `gh variable set AGENTS_ON -b false`.

## 6. Supply-chain / dependency security

- **Dependabot:** Settings → **Code security and analysis** → enable *Dependabot
  alerts* + *security updates*. `.github/dependabot.yml` opens the version PRs, seven
  days after a version comes out. (`dependabot/*` branches are whitelisted by `branch-policy`.)
- **`cargo-deny` in CI:** `deny.toml` holds the policy. The `deny` step of `./check.sh`
  checks licenses, bans and sources on every PR.
  RustSec advisories are checked by the weekly `deny-advisories.yml` workflow
  (also manual; `simulate_failure` is a dry run), which opens or updates a
  tracking issue instead of blocking unrelated PRs.
- **Secret scanning + push protection:** enable both (free for public repos).

## 7. Private vulnerability reporting

**Settings → Code security and analysis → Private vulnerability reporting → Enable**
— activates the "Report a vulnerability" button `SECURITY.md` points to.

## 8. Issues, templates, Discussions

- **Issues** on by default. Issue forms (task, bug, spike) and the one-page `SPEC_TEMPLATE.md` come from
  the shared [`andrade-filipe/.github`](https://github.com/andrade-filipe/.github) repo as community
  defaults: this repo has no `.github/ISSUE_TEMPLATE/` of its own, so GitHub uses those. The retired
  Markdown templates are in `docs/_archive/github-templates/`.
- The **PR template** (`.github/PULL_REQUEST_TEMPLATE.md`) asks for the state of the work:
  what changes, the proof, what nobody checked, what was decided alone.
- Consider enabling **Discussions** for Q&A.

## 9. Releases (the develop → main → tag flow)

Cutting a release follows the model: open a `release/x.y.z` PR from `develop` into
`main`, merge it, then tag `main`.

```bash
git switch develop && git switch -c release/0.23.0
gh pr create --base main --head release/0.23.0 --title "release: v0.23.0" --fill
# after merge:
git switch main && git pull
git tag v0.23.0 && git push origin v0.23.0
gh release create v0.23.0 --generate-notes
```

Version floor: tags must be **≥ v0.20.0** (v0.20/0.21/0.22 already exist); don't
regress to `v0.1x`. `release.yml` builds artifacts on tag.

## 10. Community standards checklist

**Insights → Community Standards** should be all green: README, LICENSE,
CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, issue+PR templates, CODEOWNERS.

## 11. Citation (nice-to-have)

Add a `CITATION.cff` at the repo root for a "Cite this repository" button — once the
article's final citation/DOI is known.

---

### Quick checklist

The first four belong to the change of 2026-12-30 and are ticked when they are on. The others were
verified on 2026-06-26.

- [ ] Default branch = `develop`, auto-merge on, head branches deleted after a merge
- [ ] Ruleset `line` on `develop`, with nobody in the bypass list; the classic protection of `develop` off (§4.3)
- [ ] `main`: 1 approval and the check `line / check`, in place of the two old ones (§4.3a)
- [ ] The variable `AGENTS_ON`, the environment `line`, and the login the reviewer uses
- [x] **`v1-feature-complete` locked** (read-only frozen archive)
- [x] **Release tags `v*` protected** — only the admin can create/trigger releases (§4.3b)
- [x] **Fork PR workflows require approval** for all outside collaborators (Settings → Actions)
- [x] Default workflow token = **read-only** (`actions/permissions/workflow`)
- [x] Secret scanning + push protection + Dependabot security updates on
- [x] Sidebar shows **Apache-2.0**
- [ ] Private vulnerability reporting on (confirm in Settings → Code security)
- [ ] About: description + topics + (optional) website; social preview uploaded
- [ ] Discussions enabled (optional)
- [ ] Community Standards all green
