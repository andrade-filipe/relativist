# W1 — Upstream, Paved Road and the Decisions That Shape the Rest — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** From the end of W1 on, every piece of Relativist work is an issue in a Project, the paved road
(templates, intake gate, reusable CI) lives in `andrade-filipe/.github`, and merging no longer needs an
admin bypass.

**Architecture:** Two repos. `andrade-filipe/.github` holds the standard (labels, issue forms, the
`intake` gate, reusable workflows, cross-repo automations with the one Project token). Relativist becomes a
thin caller of it and gets its backlog migrated into issues. Gate decisions (D1–D4) come first because
they change how tasks are wired, not whether they exist.

**Tech Stack:** GitHub Issues (types, fields, sub-issues, dependencies), Projects v2, GitHub Actions
(reusable workflows, pinned by SHA), `gh` ≥ 2.108, github-script, cargo-deny, semgrep, cargo-nextest,
CodeRabbit.

**Spec:** `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` (§7.0, §7.1 U1–U9, §7.5 Q2–Q11,
C2–C4, §7.7 S1, §8 W1). Account vs organization facts: the maintainer's private note
`comparacao-conta-vs-org.md` (sources accessed 2026-12-18), summarised in D1 below.

## Global Constraints

- Branches `feature/w1-<slug>` from `develop` (Relativist) or `main` (`.github`); PRs only; the maintainer merges.
- Every Action pinned by full SHA with a `# vX.Y.Z` comment; `permissions:` least privilege per job; `zizmor` clean.
- Cross-repo automations run only in `.github`, only on `schedule` / `workflow_dispatch`, never on fork events;
  they hold the only Project token as a repo secret.
- Bulk issue operations (label sync, backlog migration) run **dry-run first**, idempotent (`<!-- src: … -->` markers).
- Public repos: nothing about the maintainer's employer, clients or private products.
- Definition of Ready (design §7.1) is what `intake` enforces; no task here weakens it.

## Already done before W1 (night of 2026-12-17/18)

- W0 PRs (log filter, connect timeout, advisories, Extended Tests) — merge them first; W1 assumes them.
- Q2 (full `deny.toml`, replaces `cargo audit`) and C2 (SHA pins, zizmor) — one PR, based on the advisories branch.
- U8 partly: the W0 PRs and the bincode / rustls-pemfile issues exist; the rest of U8 is Task 6.
- `.github` draft exists locally (`labels.yml`, issue forms, `intake.yml` + 7 tests, `rust-ci.yml`,
  `label-sync.yml`, `self-check.yml`) — not published.

## Decision gates (maintainer) — before Task 1

| # | Decision | Default if undecided | What it changes |
|---|---|---|---|
| D1 | Personal account or a free organization | **Stay personal** (no transfer while PRs are open; reversible later) | Personal: issue types/fields are GA since 2026-11-11 (no longer an org advantage); Project automation uses a **classic PAT** (GitHub's docs recommend an App only for org projects); no merge queue (already out under GitFlow-lite). Org: an App can own Project automation and org secrets; merge queue on public repos; transfer moves Pages URL (`andrade-filipe.github.io/relativist` → `<org>.github.io/relativist`, not redirected) |
| D2 | Agent identity: GitHub App or machine account | App if D1 = org; machine account if personal | who opens agent PRs, what CODEOWNERS review means, where its token lives |
| D3 | Publish `andrade-filipe/.github` (public) | — (blocks Tasks 1–3) | the paved road becomes callable |
| D4 | Install CodeRabbit on Relativist | — (blocks Task 8) | AI review on every PR |

Record the answers in `docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md` (new rows).

---

### Task 1: Publish `.github` with labels and label sync (U1)

**Files:** existing draft in `~/repos/filipe-andrade/dotgithub` → new public repo `andrade-filipe/.github`.
- [ ] Re-run the draft's checks: `node tests/intake.test.mjs` (7/7), `zizmor .github/workflows` (clean).
- [ ] Create the repo, push `main`, add secret `LABELS_TOKEN` (fine-grained PAT: Issues RW on the owner's repos).
- [ ] `gh workflow run label-sync.yml` (dry-run default) → the run log lists the label diff for Relativist.
- [ ] Re-run with `apply=true` → `gh label list -R andrade-filipe/relativist` shows all 10 labels.

### Task 2: Issue forms + spec template (U2, S1)

**Files:** `.github/ISSUE_TEMPLATE/{task,bug,spike}.yml` (task/bug exist; add spike), `SPEC_TEMPLATE.md`
(≤ 1 page: intent, out of scope, when not to act, acceptance as commands, assumption register).
- [ ] Add `spike.yml` (question, time box, exit criterion, assumptions to confirm).
- [ ] Add `SPEC_TEMPLATE.md`; link it from the task form's "spec source" field.
- [ ] Open one test issue from each form in Relativist → every section renders; close them as `not planned`.

### Task 3: `intake` gate live on Relativist (U3)

**Files:** Relativist `.github/workflows/intake.yml` (thin caller of `.github`'s reusable `intake.yml` at a SHA).
- [ ] Make `.github`'s `intake.yml` callable (`on: workflow_call`), keep its tests green.
- [ ] Caller in Relativist on `issues: [opened, edited, labeled]`, `permissions: issues: write`.
- [ ] Fixture check: an issue with an open `- [ ]` assumption gets `needs-clarification` and loses
  `agent-ready`; fixing it swaps to `needs-triage`. Done = both transitions observed on two test issues.

### Task 4: Projects "All" and "Relativist Roadmap" (U4) — human UI + agent script

**Files:** `.github/scripts/project-schema.sh` (idempotent `gh project field-create` calls).
- [ ] Maintainer creates the two Projects in the UI (user-level under D1 = personal).
- [ ] Script creates fields: Status, Horizon (Now/Next/Later/Someday), Week (iteration), Area, AI cost (number).
  Priority and Effort come from **issue fields** (GA on personal repos since 2026-11-11), not Project fields.
- [ ] Maintainer creates the 7 views (Now, Agent queue, Needs me, Triage, By project, Stalled, Roadmap);
  `gh project field-list <n> --owner andrade-filipe` shows the schema.

### Task 5: `sync-project` (U5)

**Files:** `.github/.github/workflows/sync-project.yml` (cron `*/15 * * * *` + dispatch), secret `PROJECT_TOKEN`
(classic PAT `project, repo` under D1 = personal; App token under D1 = org).
- [ ] Workflow lists open issues/PRs of the configured repos (start: Relativist) and adds missing ones to "All".
- [ ] Done = an issue created in Relativist appears in "All" within 15 min (check one run).

### Task 6: First real issues (U8, rest)

- [ ] Open, labelled and in the Project: CHANGELOG gap v0.20–v0.23, semgrep triage (18 findings),
  machete findings (4 deps), `kb` migration epic (M-slices with sub-issues), Q6/Q3 below.
  Done = ≥ 7 issues from the baseline in "All".

### Task 7: Migrate the open backlog (U7) — approval lane

**Files:** `.github/scripts/migrate-backlog.mjs`, manifest `docs/_archive/backlog/migration-manifest.yaml`.
- [ ] Build the manifest from `docs/_archive/backlog/` (active TASKs → Epics with sub-issues and
  `blocked by`) and `docs/_archive/next-steps.md` (roadmap → Spike/Feature, `needs-clarification`, Horizon Someday).
- [ ] **Maintainer reviews the manifest** (this is the approval).
- [ ] Dry-run prints the issue plan; apply; re-run is a no-op (idempotent). Done = origin count = issue count;
  `BACKLOG.md` and `next-steps.md` get a "tracking moved to issues" header.

### Task 8: Review and merge rules (Q9, Q10, Q11)

- [ ] (D4) `.coderabbit.yaml`: path instructions (pure core under `relativist-core/src/{net,reduction}`,
  "skip style — fmt/clippy own it", cite KB node ids once K2 lands). Done = CodeRabbit comments on the next PR.
- [ ] Q10: replace the branch rule on `develop`/`main` with a ruleset: required checks (fmt, clippy, lib tests,
  deny, zizmor) + CODEOWNERS review for PRs from the agent identity (D2); 0 required approvals for the
  owner's own PRs; no admin bypass by default; merge method consistent with release PRs.
  Done = a PR with a red required check cannot merge, a green one merges without bypass.
- [ ] Q11: PR template adds "Closes #N", failing-test evidence, AI cost + run link, "I read and understand every line".

### Task 9: CI on the paved road (C3, Q3, Q6)

- [ ] C3: Relativist `ci.yml` becomes a caller of `.github`'s `rust-ci.yml` at a SHA (lint, test, deny, coverage).
  **Coupling to fix in the same PR:** `relativist-core/tests/spec22_streaming_no_recycle.rs` (IT-0591-04/05)
  reads the text of `ci.yml` and asserts its `run: cargo test` lines; once `ci.yml` is a thin caller those
  lines are gone and the tests fail (in the optional Extended Tests tier, so silently). Replace them with a
  check on the reusable workflow's inputs (the feature column) or delete them with a reason.
- [ ] Q3: nextest in `rust-ci.yml` with JUnit upload; `cargo test --doc` stays.
- [ ] Q6 (informative first): semgrep `p/rust` + project rules replacing the two grep lint steps; triage the 18
  baseline findings in the issue from Task 6. Done = semgrep job green, grep steps gone.

### Task 10: Release model decision (C4 design only)

- [ ] Write the release-plz spike plan (`pr_branch_prefix = "release/"`, base `main`, `publish = false`) and the
  CHANGELOG backfill; record the decision in an ADR (`docs/adr/0002-release-model.md`). Build is W6.

## Done for W1 (design §8)

Findings and open backlog are issues in the Project; CodeRabbit reviews a PR; no admin bypass needed.

**Cost:** ~8–10 Sonnet sessions; Actions free (public repos); the Project token is a classic PAT under
D1 = personal. Maintainer time: D1–D4, Project UI and views (~30 min), manifest review.
