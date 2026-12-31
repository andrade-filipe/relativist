# W3 — First Harness Changes, Each Through the Eval Gate — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Get a baseline number for the current harness, then change the harness in three measured packages, while the
specs move into the Knowledge Base (KB) and the public site goes live.

**Architecture:** Two repos. `andrade-filipe/evals` (private) gets the missing eval pieces and runs the campaigns.
Relativist (public) gets everything else as small PRs into `develop`. A *harness change* is any change to what an agent
reads: `CLAUDE.md`, `AGENTS.md`, `.claude/`, agent hooks, ignore rules, and docs an agent is told to read.

**Tech Stack:** Rust 1.96 and `cargo xtask kb`; semgrep 1.189.0 (as in CI); Harbor (pinned in the private repo); Astro
Starlight with `starlight-llms-txt` and `starlight-links-validator` (new, only under `site/`).

**Spec:** [design](../specs/2026-12-17-padrao-profissional-design.md) §7.0, §7.2, §7.6, §7.6.1, §7.7, §7.8, §8 row W3.
Status: [current phase](../../current-phase.md). Issues: #57, #63–#67. **Sibling files:** the
[draft `AGENTS.md`](../specs/2026-12-24-agents-md-draft.md) (K6) and the [rules-to-checks table](../specs/2026-12-24-claude-md-rules-to-checks.md) (H2).

## Summary

Bucket **A** = can merge before the baseline. **B** = prepare on a branch, do not merge. **C** = only after the baseline.

| # | What | Bucket | Lane | Depends on | Size |
|---|---|---|---|---|---|
| 1 | Harness as a campaign variant | A | agent | — | 1 PR (private), ~300 lines |
| 2 | 10 more eval tasks, 15 at the default of decision 14 (E3b) | A | agent | the first 20 merged | 2 or 3 PRs (private), 5 tasks each |
| 3 | Two adapters, ready but not run (E7) | A | approval | 1 | 1 PR (private), ~150 lines |
| 4 | Campaign files: pilot, baseline, cadence (E9) | A | approval | 1, 3 | 1 PR (private), ~120 lines |
| 5 | Kernel that supports the network isolation | A | human | — | no PR |
| 6 | Pilot: 3 tasks × 1 trial × 2 cells | A | human | 1, 3, 4, 5, the first 20 merged | 6 runs |
| 7 | Baseline of the current harness | A | human | 2, 6 | ≥30 tasks × trials × 2 cells |
| 8 | Close M3: verdict on the 7 dropped rows | A | human | — | 7 rows, 1 small PR |
| 9 | Catalog generator, tool only (K2) | A | agent | — | 1 PR, ~300 lines |
| 10 | `kb check --strict` in CI (K2) | A | approval | — | 1 PR, ~10 lines |
| 11 | Site builds in CI (K3) | A | agent | — | 1 PR, ~250 lines + lockfile |
| 12 | Site published (K3) | A | approval | 11 | 1 PR, ~60 lines |
| 13 | Checks for the "must" rules (H2) | A | agent | rules table; for F1, the release path confirmed and PR #52 merged or moved | 4 PRs, ≤150 lines each |
| 14 | ADR 0003: this standard (K6) | A | approval | — | 1 PR, ~120 lines |
| 15 | Fresh gold questions (M5) | A | agent | 8 | 1 PR (private), ~60 questions |
| 16 | Migrate the 26 other specs (M4) | A | agent | 8, 15 | 22 PRs, ≤70 ledger rows each |
| 17 | Decisions still in force become records (M6) | A | approval | 8 | 1 list PR, then ≤5 records per PR |
| 18 | Script that rewrites `SPEC-NN` comments (M7) | A | agent | 16, first cluster | 1 PR, ~250 lines |
| 19 | Package P1: slim harness (H1, H3) | B → C | approval | 1 | 1 PR, mostly deletions |
| 20 | Package P2: `AGENTS.md` (K6, S2, S3, H2, H4) | B → C | approval | 13, 19 | 1 PR, ~200 lines |
| 21 | Package P3: agents read the KB (K2, M8 part 1) | B → C | approval | 9, 16, 17, 20 | 1 PR, ~400 lines |
| 22 | Change gate, once per package | C | human | 7, the package | 1 campaign each |
| 23 | Rewrite the code comments (M7) | C | agent | 18, P3 merged | ~6 PRs, one per module group |
| 24 | Remove the old corpus (M8 part 2) | C | approval | P3 merged | 2 PRs, almost all deletions |
| 25 | Close the wave | C | agent | all of its wave | 1 PR in each wave, ~20 lines |

**Two waves.** On 2026-12-24 the maintainer split W3 (decision 12):

- **W3a:** tasks 1–8, 10–14, 19 and 20, with the gates of P1 and P2. It ends with a first verdict and the live site.
- **W3b:** tasks 9, 15, 16, 21 and 24, with the gate of P3. It starts with SPEC-04; the rest of 16 is decided after that. It ends with the
  specs out of the tree.
- **Postponed, no date:** 18, 23, the part of 17 that W3b does not need, and the weekly drift and monthly rotation of 4. So 24 no longer
  waits for 23, and 21 waits only for the part of 17 that is kept.

**Order of execution.** Start with 1, 5 and 8. Task 2 starts when the first 20 eval tasks are merged in the private evals repo;
on 2026-12-24 they were still in validation ([current phase](../../current-phase.md)).

```
W3a          1 ─▶ 3 ─▶ 4 ─▶ 6 pilot ─▶ 7 BASELINE ─▶ 22(P1) ─▶ 22(P2) ─▶ 25
             (5 and the first 20 tasks before 6; 2 before 7)
  any time:  8 · 10 · 11 ─▶ 12 · 13 · 14          on branches meanwhile: 19 ─▶ 20
W3b          15 ─▶ 16, with the kept part of 17 next to it ─▶ 21 ─▶ 22(P3) ─▶ 24 ─▶ 25
  any time:  9
```

## Execution table

State and minutes as of 2026-12-25. "New" = not in this branch's tree. "Next to" = shares no listed file; "Waits for" still applies.
**Local** = machine minutes on 4 cores; nothing was timed, so only text-only work has a number.
**GitHub** = per `ci.yml` run, wall clock: median 1.8 min of the 9 successful runs among the last 10 (1.6 to 3.6). A run is repeated on
each push to a PR; other workflows were not measured. In the private repo, 20 eval tasks validated 3 times each used 47 and 49 billed
minutes, about 15 and 16 by the clock, because the jobs run side by side.
Other open PRs: #81 (this plan), #80 (release), #83 (PR template), #52 (backlog manifest), #95 (draft: SPEC-01, 05, 20 and
`coordinator.rs`), #96 to #98 (Dependabot; #96 also edits `ci.yml`).

### W3a

| Task | Files it creates or edits | Waits for | Proof | Next to | Local min | GitHub min | State |
|---|---|---|---|---|---|---|---|
| 1 | private repo | — | see Task 1 | done | not measured | not measured | merged |
| 2 | private repo | first 20 merged; decision 14 sets the count | see Task 2 | all public tasks | not measured | not measured for this set | merged: 15 tasks, 30 in all without the 5 process tasks |
| 3 | private repo | 1 | see Task 3 | done | not measured | not measured | merged |
| 4 | private repo (weekly and monthly files: postponed) | 1, 3; decision 13 | `uv run shared/campaign.py dry-run <file>` | all public tasks | not measured | not measured | pilot, baseline and the gate file of P1 merged, none approved; those of P2 and P3 left |
| 5 | none (machine setup) | maintainer | `zcat /proc/config.gz \| grep CONFIG_NFT_FIB_INET` | all | not measured | 0 | — |
| 6 | none | 1, 3, 4, 5, first 20 merged; his OK | see Task 6 | no local cargo next to it | not measured | 0 | — |
| 7 | `docs/current-phase.md` | 2, 6; his OK | see Task 7 | no local cargo next to it | not measured | 1.8 | — |
| 8 | `docs/kb/_migration/pilot-report.md`; nodes in `docs/kb/` if one is restored | maintainer | see Task 8 | all but 16, 17 | 0 | 1.8 | — |
| 10 | `.github/workflows/ci.yml`, `docs/TESTING.md`, `xtask/README.md` | — | job `Knowledge base (xtask kb)`: see Task 10 | all but 9, 13, 21, 24 | not measured | 1.8 | PR #92, draft, checks green |
| 11 | new: `site/`, `.github/workflows/site.yml`; `.github/dependabot.yml`, `.gitignore` | — | `cd site && npm ci && npm run build && test -f dist/llms.txt` | all but 12 | not measured | not measured (new workflow) | PR #100, draft, checks green |
| 12 | `.github/workflows/site.yml` (new in 11) | 11; maintainer: Pages settings; decision 8 | `curl` of `llms.txt` prints 200: see Task 12 | all but 11 | 0 | not measured (deploy job) | — |
| 13 | new: `.semgrep/core.yml`, `.semgrep/crates.yml`; `docs/TESTING.md`, `relativist-core/src/bench/memory_probe.rs`; F1: `.github/workflows/branch-policy.yml`, `docs/MAINTAINER-GITHUB-SETUP.md` | F1: release path confirmed, PR #52 merged or moved | `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .` | all but 10, 19, 21, 23, 24 | not measured | 1.8 | order 1: PR #91, green; 3 and 4: PR #99, draft, after #91; 2 (F1) left |
| 14 | new: `docs/adr/0003-professional-standard.md` | his OK | `grep -m1 '^status:' docs/adr/0003-professional-standard.md` | all | 0 | 1.8 | PR #82, draft, checks green |
| 19 | `.claude/skills/`, `.claude/rpi-pipeline/`, `.claude/open-source-readiness/`, `.claude/agents/README.md`, `docs/MAINTAINER-GITHUB-SETUP.md`, new `.claude/settings.json`; `.claudeignore` (deleted) | 1; merge: 22 | `ls .claude/skills`; `lychee`: see Task 19 | all but 13, 21, 24 | 0 | 1.8 | PR #102, draft, checks green |
| 20 | new `AGENTS.md`; `CLAUDE.md`, `CODING_STANDARDS.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `SECURITY.md`, `.coderabbit.yaml`, `.claude/agents/researcher.md`, `.github/PULL_REQUEST_TEMPLATE.md` | 13, 19; merge: 22 | `wc -l < AGENTS.md`; see Task 20 | all but 21, 24 | 0 | 1.8 | PR #93, draft, checks green; shares the PR template with #83 |
| 22 | none (verdict on the package PR); W3b runs it again for P3 | 7 and the package | see Task 22 | no local cargo next to it | not measured | 0 | — |
| 25 | `docs/current-phase.md` (once more at the end of W3b) | all of its wave | exit checks of design §8 | all but 7, 21, 24 | 0 | 1.8 | — |

### W3b

| Task | Files it creates or edits | Waits for | Proof | Next to | Local min | GitHub min | State |
|---|---|---|---|---|---|---|---|
| 9 | `xtask/src/main.rs`, `xtask/src/kb/` (`mod.rs`, `links.rs`, new `catalog.rs`), new `xtask/tests/catalog.rs`, `xtask/tests/fixtures/`, `xtask/README.md` | — | `cargo test -p xtask` | all but 10 | not measured | 1.8 | PR #101, draft, after #92, checks green |
| 15 | private repo | 8 | see Task 15 | all public tasks | 0 | not measured | — |
| 16 | new nodes in `docs/kb/`; `docs/kb/_migration/ledger.csv`, `docs/kb/_migration/SCHEMA.md` | 8, 15; PR #95 for SPEC-01, 05, 20 | `cargo xtask kb check --strict`; see Task 16 | all but 8, 17 | not measured | 1.8 per PR | — |
| 17 (kept part) | new records in `docs/adr/` or `docs/kb/decision/`; comments in `relativist-core/src/`: `error.rs`, `partition/helpers.rs`, `partition/streaming.rs`, `protocol/coordinator.rs` | 8; he marks the list | `lychee --offline <list>`; see Task 17 | all but 8, 16, 23; PR #95 | not measured | 1.8 per PR | — |
| 21 | `.claude/agents/researcher.md`, `.claude/agents/doc-catalog.md`, `.claude/skills/doc-curator/SKILL.md`, `CLAUDE.md`, `AGENTS.md`, `docs/README.md`, live docs under `docs/` | 9, 16, kept 17, 20; merge: 22 | `cargo xtask kb catalog --check`; see Task 21 | all but 7, 10, 13, 19, 20, 24, 25 | not measured | 1.8 | — |
| 24 | `docs/specs/`, `docs/_archive/` (deleted); `README.md`, `CONTRIBUTING.md`, `CODING_STANDARDS.md`, 15 live docs, `.github/CODEOWNERS`, `.github/workflows/branch-policy.yml`, `docs/kb/README.md` | P3 verdict, P3 merged | `test ! -d docs/specs && test ! -d docs/_archive && echo gone` | all but 10, 13, 19, 20, 21, 25 | 0 | 1.8 per PR | — |

### Postponed, no date

| Task | Files it creates or edits | Waits for | Proof | Next to | Local min | GitHub min | State |
|---|---|---|---|---|---|---|---|
| 18 | new `scripts/spec-refs.*` with tests | 16, first cluster | see Task 18 | all | not measured | 1.8 | — |
| 23 | `.rs` files under `relativist-core/`, `relativist-cli/` | 18, P3 merged | `grep -rE 'SPEC-[0-9]{2}' …`: see Task 23 | all but 13, 17 | not measured | 1.8 per PR | — |

**Same file, one after the other:** `TESTING.md` 10, 13; `xtask/README.md` 9, 10; `MAINTAINER-GITHUB-SETUP.md` 13, 19;
`branch-policy.yml` 13, 24; `CLAUDE.md`, `AGENTS.md`, `researcher.md` 20, 21; root docs 20, 24; `docs/kb/` 8, 16, 17; `current-phase.md` 7, 21, 25.
**Can go on with no answer:** the review of what is in a draft. Every other task waits for a merge, a measurement or the maintainer.

## What only the maintainer decides

| # | Decision | Default in this plan |
|---|---|---|
| 1 | Accept or reject the 7 `dropped` rows of the pilot (Task 8) | none: Tasks 15–18 and 21 wait |
| 2 | The pilot, then the baseline: one OK each, with the cost shown (Tasks 6, 7) | none: nothing paid runs without it |
| 3 | Trials per task | 5, the same in the baseline and the change gate; decision 13 may change it |
| 4 | Three packages, or one campaign per slice | three: cheaper, but *worse* does not say which part did it |
| 5 | What an *inconclusive* verdict allows; fix it **before** the first gate | merge if no secondary metric shows a regression |
| 6 | Budget of agent sessions for M4 and M5 | approve one PR (SPEC-04), read its cost, then the rest |
| 7 | When a new check blocks (Tasks 10, 13) | **answered on 2026-12-25: at once**, `kb check` included |
| 8 | Publishing the site, and from which branch (Task 12) | from `develop`, after he sees the local build |
| 9 | Where decisions live | project and process in `docs/adr/`; engine design in `docs/kb/decision/` |
| 10 | H1: archive folder or delete | delete: git history and the tag `sdd-archive-2026-12` keep the files |
| 11 | Who merges into `develop`: the design and this plan disagreed, see below | the design's rule: only he merges. `main`: only he merges, in every option |
| 12 | One wave, or W3a and W3b with parts postponed; see below | **answered on 2026-12-24: W3a and W3b** |
| 13 | The campaign design: about 1,206 runs, or fewer; see below | the approved one: 5 trials, one gate per package |
| 14 | The 5 process tasks in the baseline; see below | out until he approves them; meanwhile 5 more tasks of another kind take their place |
| 15 | CI checks before the baseline (Tasks 10, 13); see below | **answered on 2026-12-25: yes** |

**Decisions 11 to 15 in full.** An independent review of this plan (2026-12-24) raised them. He answered 12 on 2026-12-24
and 15 on 2026-12-25; 11, 13 and 14 are open. The tasks below are written for the approved design, and change only after his answer. "What waits" lists the tasks to ask about before
starting them; when one is next in line and there is still no answer, the default applies.

| # | Question | Options | Recommendation, and why | Default if he does not answer | What waits |
|---|---|---|---|---|---|
| 11 | Who may merge a PR into `develop`? | **A.** Only the maintainer. Design §7.0: "Merge is always the maintainer's"; the decision log (D2) says the same. **B.** Anyone, on green CI and an independent review: what this row said before. **C.** The maintainer, or an agent on his explicit instruction for that PR | **C.** He still decides every merge, but does not have to do each one by hand. This changes design §7.0 and the decision log (D2: the maintainer reviews and merges): the decision stays his, the act does not | A | no task; each finished PR waits for him. The line "A person merges" in the draft `AGENTS.md` follows the answer (20) |
| 12 | Split W3 in two and postpone part of it? | **A.** One wave. **B.** W3a = 1–8, 10–14, 19, 20 and their gates. W3b = 9, 15, 16, 21, 24 and the gate of P3, with SPEC-04 first and a decision on the rest after it. Postponed: M7 (18, 23), most of M6 (17), weekly drift and monthly rotation (part of 4) | **Answered: B.** The first verdict and the live site come sooner, and Task 16 alone is 22 PRs. M7 can wait because the aliases in the nodes keep most old ids resolvable; 24 would then no longer wait for 23, and 21 would wait only for the part of 17 that is kept. The price: "specs retired from the tree" leaves the W3 exit check of design §8 and moves to W3b, so the design changes | — | nothing: answered |
| 13 | Which campaign design, and which question does it answer? | **A.** As approved: 6 + 300 + 3 × 300 = **1,206 runs**. **B.** The same shape with 3 trials: 6 + 180 + 3 × 180 = **726**. **C.** Three interleaved arms in one campaign (baseline, P1, P1+P2), then P3 against its base, plus one control trial per task in each campaign: 6 + 270 + 180 + 60 = **516** | **C**, with the question fixed beforehand: "not worse by more than X points", X chosen by him, and tokens per run compared too, since P1 and P3 claim to save context. It is 43% of the runs of A, and the first arm *is* the baseline, so nothing merges before it has a number. The price is below | A | 4 (baseline and gate files), 7, 22. Not 1, 2, 3, 5 and 6 |
| 14 | May the 5 process tasks (E5) enter the baseline? | **A.** He approves them in the private evals repo; the first 20 and 10 new ones make 30. **B.** They stay out; 25 remain, so Task 2 grows from 10 to 15 new tasks | **A.** They measure how an agent works, which no other kind does, and reading them costs no run. The W2 plan already says no campaign uses them before his approval | B | the final count in 2, and the task lists of 4, 7 and 22. The pilot uses approved kinds only. **Under B the baseline and P1 go on, but the gate of P2 (22) cannot run, so 21, 23, 24 and 25 wait too** |
| 15 | May CI steps, semgrep rules and lints land before the baseline? | **A.** Yes: they are gates of the repository. **B.** No: they wait like the harness | **Answered: A.** The baseline is pinned to a recorded variant, and a campaign run does not run this repo's CI | — | nothing: answered |

**The price of 13 C.** Fewer trials mean more noise per task, and design E9 (5 trials) changes. P1 and P2 must both be ready before the
first campaign, so 13, 19 and 20 move ahead of 7. 13 C also needs decision 14 = A, because P2 is in its first campaign. If P1 turns
out *worse*, P2 needs a campaign of its own (210 runs more, control included).
No total above includes repeated gates, weekly drift or monthly rotation.

**What each size can see. These are estimates, not simulations;** only the first row comes from the design (§7.2).

| Tasks × trials, per arm | Runs per arm | Smallest change seen with 80% power | How it was scaled |
|---|---|---|---|
| 20 × 5 | 100 | about 17 points | the design's simulation |
| 30 × 5 (13 A) | 150 | about 14 to 15 | 17 × √(20/30) = 13.9; a curve through the design's two figures (17 at 20 tasks, 9 at ~100) gives 14.5 |
| 30 × 3 (13 B, C) | 90 | about 14 to 18 | low end: all the noise is between tasks, so trials do not matter; high end: all of it is between runs, 17 × √(100/90) = 17.9 |

Slimming files will rarely move results that much, so *inconclusive* is the likely verdict in every option, and the gate mostly stops
large harm. The same limit holds for X: with a 95% interval, a harmless package passes "not worse by more than X" 80% of the
time only when X is about the figure in the table. A smaller X needs more tasks, not more trials (design §7.2).

**Showcase?** Yes: the site (Tasks 11, 12) is the public face of the KB, with real nodes and no mock.
**Live tracking?** No new tool: the roadmap Project shows the queue and each campaign writes a report. Dashboards are W4.

## Global Constraints

- **No agent starts a paid run.** A campaign runs only when the maintainer types the command, after he sees the cost.
- No package merges before the baseline has a number **and** Task 22 gave that package a verdict.
- One task = one issue. #63–#67 cover M4–M8; replace their placeholder acceptance with the commands below.
- Branch `feature/w3-<slug>` from `origin/develop`, PR into `develop`. The private repo uses its `main`.
- Whoever implements does not verify. The PR body names the reviewer and shows the output of the done-criterion.
- ≤ ~400 changed lines per PR, not counting deletions, lockfiles and generated files.
- Local cargo work: one job at a time (`taskset -c 0-3 <cmd>`), never next to a benchmark or a campaign.
- Actions pinned by full SHA, least privilege per job, `zizmor .github/workflows` clean.
- Public repo: no employer, client or private product; no eval task content; nothing on how tasks are graded.
- `reproduce_article/` and `docs/article_read_only/` are frozen. No task edits them, even to fix a link.

## Review Focus

1. A package PR that also changes code or tests → reject: the verdict must be about the harness only. *(19–21)*
2. A `dropped` row whose fact is not in the place it points to → reject. *(16)*
3. A `verified_by` test that exists but does not check the statement → reject: `kb check` sees only the name. *(16)*
4. The comment rewrite changes a string that a user or a test sees → reject. *(23)*
5. A check that passes because it looked at nothing → each check prints how much it examined, next to the expected number, and
   fails on a seeded bad case. *(1, 8–13, 16–18, 21)*

## Phase 1 — Eval line

### Task 1: The harness as a campaign variant (private repo)
**A:** eval tooling only. **Problem:** a task starts from an old commit, so it carries the harness of that commit. A W3
change would reach no task, and two tasks could run under different harnesses.
- [ ] A variant = a list of paths, the commit they come from, and the paths to **remove** (P1 and P3 delete files).
- [ ] A tool writes a copy of each task that already contains the variant, so no overlay feature of Harbor is needed. The baseline is a
  variant too: the `develop` harness at a recorded commit, on **every** task.
- [ ] The baseline list has only what tells an agent how to work: `CLAUDE.md`, `.claude/`, the ignore file and the two coding guides. Docs
  stay as each task has them, and a report lists the names that then lead nowhere. When a package changes docs (P3), **both**
  arms of its gate list those docs from the same base commit, before the package in one and after it in the other, and both go through
  the leak check. A missing path or commit stops the campaign.
- [ ] Each run records the variant name and commit.
- [ ] **Leak check.** The files of a variant come from today's `develop`, and a text written after a task's base commit can describe that
  task's fix. For each task, a script lists the overlaid text that mentions what its fix added. A hit excludes the file from **every**
  arm, the baseline included, or drops the task; drop the task when the exclusion would remove a large part of a package. The
  exclusions are recorded with the variant.
- [ ] The script prints tasks checked, files scanned and terms searched per task, and fails when any of them is 0. A task with no
  usable term is read by hand. P3 is the most exposed, because only its arm is told to read the KB: run the check again for each package (Task 22).
- **Done when:** the private test suite passes with cases for add, replace, remove, missing path, a seeded leak (caught) and an empty
scan (fails); no model runs. A second agent applies two variants to one task and compares the trees.

### Task 2: E3b — ten more tasks (private repo)
**A:** eval content only. Built and validated like the first 20, with no model. Prefer commits under 200 lines, in modules not covered yet.
- [ ] Five of the first 20 are process tasks, which no campaign may use before the maintainer approves them (decision 14). Without
  that approval this task needs 15 new tasks, not 10.
- **Done when:** the validator passes three times on each new task with the same result, and it lists ≥30 valid tasks of approved kinds.

### Task 3: E7 — two adapters, ready but not run (private repo)
**A:** eval tooling only. Claude Code (built into Harbor) and the control (mini-swe-agent), versions pinned.
- [ ] No model call here. The pilot is the first real call, so it replaces the design's separate smoke run.
- [ ] Write down which instruction files each harness reads. A control that reads none measures drift, not a package.
- **Done when:** a dry run lists both cells with pinned versions and starts nothing.

### Task 4: E9 — campaign files (private repo)
**A:** files that describe runs and start nothing.
- [ ] `pilot` (6 runs), `baseline`, `change-gate` (≥30 tasks, 5 trials, two arms interleaved), weekly drift (control only),
  monthly rotation. A nightly smoke only with a local model. Trials and arms follow decision 13.
- [ ] This task writes the weekly and monthly files; nobody runs them yet. Before the first one, the maintainer says who starts it
  and on which day (decision 12 postponed both).
- **Done when:** `uv run shared/campaign.py dry-run <file>` prints the table, and exits 2 (blocked) for every paid cell without approval.

### Task 5: Kernel precondition (maintainer)
**A:** machine setup. The current WSL2 kernel (6.6.87.2) lacks `CONFIG_NFT_FIB_INET`, so Harbor on Docker refuses the network
isolation. A newer kernel is the likely fix. Running without isolation is not a fallback.
- **Done when:** `zcat /proc/config.gz | grep CONFIG_NFT_FIB_INET` prints `=m` or `=y`, and an isolated task starts, with no model in it.

### Task 6: Pilot (maintainer runs it)
**A:** changes no file agents read.
- [ ] Pick 3 merged tasks of kinds already approved (decision 14).
- [ ] An agent prepares one message: command, 6 runs, estimated cost, spend cap. The maintainer approves and types the command.
- [ ] An agent reports cost, time and disk per run, projected to the baseline and to one gate.
- **Done when:** 6 of 6 runs have a result and that table exists. A tooling failure means: fix, ask for a new OK, repeat.

### Task 7: Baseline (maintainer runs it)
**A:** it *is* the baseline. At the defaults: 30 tasks × 5 trials × 2 cells = 300 runs.
- [ ] The leak check (Task 1) is clean for every task in the list, or its exclusions are recorded.
- [ ] Record the variant commit. Show the projected cost. The maintainer approves and starts it.
- **Done when:** a result with its interval exists for ≥30 tasks, and `docs/current-phase.md` gives the number, date and commit.

## Phase 2 — Knowledge Base

**Why A:** `CLAUDE.md` and the agent files do not point **directly** at `docs/kb/` today, and the baseline is pinned to a commit. There
is one indirect path: `researcher` is sent to the specs, and `docs/specs/README.md` mentions `docs/kb/`. So agents in daily work can
reach new nodes, but a campaign run sees only its recorded variant and the docs its task already had. The specs stay until Task 24, so nothing is lost meanwhile.

### Task 8: Close M3 (maintainer)
**A:** a review. PR #45 records his approval of the node format (2026-12-18) and says the verdict on the `dropped` rows is still open.
- [ ] Read the rows from `grep ',dropped,' docs/kb/_migration/ledger.csv` (7 today). Agree, or say what must come back.
- [ ] An agent records one line per row in `pilot-report.md`, `- M3 verdict SPEC-02/R5: agreed, <date>` (or `restore`), and restores
  any rejected fact.
- **Done when:** `grep -oE '^- M3 verdict SPEC-[0-9]{2}/R[0-9]+: (agreed|restore)' docs/kb/_migration/pilot-report.md | sort -u | wc -l`
  prints `7`, and the 7 ids are the ones the first command listed.

### Task 9: K2 — catalog generator, tool only
**A:** it does not touch `docs/README.md`; Task 21 does. **Files:** `xtask/`.
- [ ] New `cargo xtask kb catalog [--check]` (today only `kb build` and `kb check` exist). It builds the catalog tables from
  the frontmatter and keeps the text outside its markers. `--check` exits 1 when the file differs.
- [ ] Fixtures: up to date, stale, missing `title` or `summary` (finding with `file:line`), no docs (status `empty`, and `--check` exits 1).
- **Done when:** `cargo test -p xtask` passes, with a stale fixture that makes `--check` exit 1.

### Task 10: K2 — `kb check --strict` in CI
**A:** a CI rule. The tree was clean when this plan was written: `kb: ok nodes=26 edges=264 errors=0 warnings=0` (not run again in the review).
- [ ] Add `--strict` in `ci.yml`, but **write the summary first and exit with the saved code after it**. Today the report goes to a file
  and is copied to the summary by the next command, so a plain `--strict` would stop the step before anyone sees the finding.
- [ ] Refuse an empty graph: with no node files `--strict` still exits 0, because `empty` is not an error finding (`xtask/README.md`).
  Draft, not run:

```bash
code=0
cargo xtask kb check --strict --format text > "$RUNNER_TEMP/kb-report.txt" || code=$?
# here: the block that appends the report to "$GITHUB_STEP_SUMMARY", as today
if [ "$code" -eq 0 ] && ! grep -qE '^kb: ok nodes=[1-9]' "$RUNNER_TEMP/kb-report.txt"; then
  echo "::error::kb check examined no node"; code=1
fi
exit "$code"
```

- [ ] Then run `cargo test -p relativist-core --test spec22_streaming_no_recycle`: it reads that file.
- **Done when:** job `Knowledge base (xtask kb)` is green on the PR with `nodes=` ≥ 26 in its summary; red on a throwaway commit with a
  broken link, **with that link named in the summary**; and red on one that points `--root` at an empty folder.

### Task 11: K3 — the site builds in CI
**A:** output for humans. **Files:** `site/`, `.github/workflows/site.yml`, an `npm` entry in `dependabot.yml`.
- [ ] Pages come from `docs/kb/` by a sync step; no copy is committed. Skip `_templates/`, `_schema/`, `_migration/` and the old specs.
- [ ] `[[type/slug]]` becomes a site link. Use a maintained plugin; write a small transform only if none fits.
- [ ] Base path `/relativist/`. The PR job builds and never deploys.
- **Done when:** `cd site && npm ci && npm run build && test -f dist/llms.txt` exits 0 with the link validator on and 26 node pages;
a seeded broken link makes it fail.

### Task 12: K3 — the site is live
**A:** public output only. GitHub Pages is off today, and the default branch is `main`.
- [ ] Maintainer: Settings → Pages → source "GitHub Actions"; allow the chosen branch in the `github-pages` environment.
- [ ] Agent: a deploy job with only `pages: write` and `id-token: write`, on push to that branch, never on a PR.
- **Done when:** `curl -so /dev/null -w '%{http_code}' https://andrade-filipe.github.io/relativist/llms.txt` prints `200`; same for a node page.

### Task 15: M5 — fresh gold questions (private until used)
**A:** test material. The pilot's 30 questions are spent: its fixes were written knowing the lost answers.
- [ ] One agent writes ≥10 questions per cluster **from the old specs only**, each with its answer and source line. The
  agent that writes the nodes never sees them.
- **Done when:** six clusters have ≥10 questions each, and a second agent confirmed every answer in the cited line.

### Task 16: M4 — migrate the 26 other specs
**A:** see the phase note. **Files:** nodes in `docs/kb/`, rows in `ledger.csv`; the first PR extends the coverage rule in `SCHEMA.md`.

| Cluster | One PR each (requirements) | PRs |
|---|---|---|
| core | 04 (29) · 05 (43) · 01 (D1–D6, G1) with 00 | 3 |
| protocol | 06 (43) · 17 (44) · 18 (41) · 19 (56) | 4 |
| distribution | 13 (60) · 15 + 16 (33) · 20 (70) · 24 (41) | 4 |
| data | 12 (65) · 14 + 27 (59) · 21 (44) · 22 (38) · 23 (27) | 5 |
| ops | 07 (44) · 08 (44) · 09 (69) · 10 (38) · 11 (41) | 5 |
| product | 25 + 26 (50) | 1 |

- [ ] Do SPEC-04 alone first and record its agent tokens. The maintainer then approves or resizes the rest.
- [ ] Each PR: nodes, one ledger row per requirement, links to real tests. If code and spec disagree, the code wins and the row
  says so. SPEC-00 has no numbered items: one row per section. Say what is not implemented.
- [ ] M5 runs on the last PR of each cluster: one agent answers from the specs, one from the KB, a third grades. Fix a lost
  answer before the next cluster.

**Done when,** for each PR (SPEC-04 as example):
```bash
cargo xtask kb check --strict    # expected: "kb: ok nodes=N … errors=0 …", N higher than before the PR, exit 0
want() { grep -oE '\*\*R[0-9]+[a-z]*' docs/specs/SPEC-04-partition.md | tr -d '*' | sort -u; }
want | wc -l                     # expected: 29, the number in the table; anything else fails the PR, 0 above all
comm -23 <(want) <(awk -F, '$1=="SPEC-04"{print $2}' docs/kb/_migration/ledger.csv | sort -u)   # expected: no output
```
The count comes first because the last command also prints nothing when the file name is wrong. On the pilot's SPEC-02 the count is 35
and nothing is missing. SPEC-00 and SPEC-01 have no `**Rn**` items, so there `want` finds 0: replace it with a list written by hand in the
PR body before the migration starts, 7 items for SPEC-01 (D1–D6, G1) and one per section for SPEC-00 (13 `##` sections today), and
compare the same two ways.

For each cluster: KB accuracy ≥ old accuracy, with fewer tokens read; both in the PR body. The verifier reads every `dropped`
row and a third of the nodes against the code.

### Task 17: M6 — decisions still in force
**A:** no agent file points at `docs/adr/`. The archive has 1,150 files: search it, never read it whole.
- [ ] PR 1: a candidate list (decision, source file, proof in today's code). The maintainer marks what stays.
- [ ] Next PRs: ≤5 short records each. Skip what a node already says. Cover the six code comments that point into `docs/_archive/`.
- **Done when:** every item marked "keep" in the list links to a file that exists: `lychee --offline <list>` exits 0, **and** the number of
  record links in the list equals the number of "keep" items. `lychee` alone also passes on a list with no links; put both numbers in the PR.

### Task 18: M7 — the rewrite script
**A:** a tool; no source file changes yet. **Files:** `scripts/spec-refs.*` with tests.
- [ ] `SPEC-02 R6` becomes the node id, using `aliases`. Ranges, bare `SPEC-19`, `dropped` items and references inside
  strings are listed for a human, never guessed.
- [ ] Write the plain id (`invariant/port-linearity`), not tracey syntax: its spike moved to K8 and its ids need a dot.
- **Done when:** tests pass, and a dry run on `relativist-core/src` prints counts where rewritten + listed = total, and
  total equals an independent `grep` count of that folder, above 0.

## Phase 3 — Other work that can merge now

### Task 13: H2 — checks for the "must" rules
**A:** CI only (decision 15). Removing a rule from `CLAUDE.md`, correcting `CODING_STANDARDS.md` or adding an agent hook belongs to P2.
- [ ] F1 must not run on the `develop` → `main` release PR, which carries three archive files added by #49. PR #52, an open draft, adds
  two files under `docs/_archive/backlog/`: merge it, or move them, before F1 lands. The maintainer confirms the release path first,
  `develop` → `main` as in ADR 0002 or `release/x.y.z` as in the setup guide (see F1 in the rules table).
- [ ] Follow the [rules table](../specs/2026-12-24-claude-md-rules-to-checks.md), orders 1 to 4, one PR each: pure core and direction
  (S1, S2); frozen paths (F1); `SAFETY` comments and no `anyhow` (S4, S5); no print macros (L1).
- [ ] The later orders (core refactor, `unwrap`, test floor) get their own issues. They do not block this wave.
- **Done when:** `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .` exits 0, and each new check fails on a
  seeded bad example (link the red runs).

### Task 14: K6 — ADR 0003 records this standard
**A:** a record for humans. Context, the options of design §5, outcome, consequences; link the design, do not copy it.
- **Done when:** `grep -m1 '^status:' docs/adr/0003-professional-standard.md` prints `status: accepted`, after his OK.

## Phase 4 — The three packages (write on a branch now, merge only after Task 22)

Each is one draft PR titled `[do not merge: waits for the eval gate]` and one variant. Both arms of a gate come from **one recorded
commit** of `develop`, which already has the earlier packages, and differ only in the package. `develop` keeps moving while the KB
line merges, so "today's `develop`" is not a base. **Why B → C:** all three change what agents read.

### Task 19: P1 — slim harness (H1, H3)
Today `.claude/` has 63 files, 306 KB and 11 skills. `CLAUDE.md` and the agent files name two: `doc-curator` and `beck-tdd-pattern-family`.
- [ ] Keep `.claude/agents/`, those two, and any the maintainer names. Remove the rest (54 files, 252 KB). Fix `agents/README.md`
  and `docs/MAINTAINER-GITHUB-SETUP.md` (line 179), which name removed parts.
- [ ] H3: Claude Code ignores `.claudeignore` ("it has no effect", [docs](https://code.claude.com/docs/en/permissions)), and its
  patterns match no file today. Use a `Read` deny rule in `.claude/settings.json` for `reproduce_article/results` (1,873 files).
- [ ] Do not block `docs/_archive`: `researcher` is told to read it until P3.
- **Ready when:** `ls .claude/skills` prints only the kept skills, and `lychee --offline CLAUDE.md docs/README.md '.claude/**/*.md'` exits 0.

### Task 20: P2 — `AGENTS.md` (K6, S2, S3, H2, H4)
- [ ] Start from the draft: 40–100 lines, an index, for any harness. Hold back its lines about `docs/kb/` and `docs/adr/`: they are P3.
- [ ] `CLAUDE.md` must **import** it with a line `@AGENTS.md`. With both files present Claude Code reads only `CLAUDE.md`
  ([docs](https://code.claude.com/docs/en/memory)), so "see AGENTS.md" is not enough.
- [ ] S2 (stop on an unconfirmed assumption that changes a contract) is in the draft. **Add S3**, which is not: Effort > 3 → the
  first PR proves the riskiest assumption. Add its review line to `.coderabbit.yaml` too (#78, #62).
- [ ] The stop rule must also work with no issue to write in and nobody to answer; the draft says what to do then. Keep that part, or a
  run without a person can only stall. It loosens one rule of the maintainer (his OK before code on the core, the wire format or
  security), for a branch only; the merge still needs the OK. The PR says so in its first lines.
- [ ] Drop only the rules whose check has merged (Task 13), and link the rules table. H4: complete the draft's table of model limits.
- [ ] Fix the contradictions the rules table lists in `CLAUDE.md`, `CODING_STANDARDS.md` and `CONTRIBUTING.md` (its order 7). They
  wait for this package because agents are sent to those files.
- **Ready when:** `wc -l < AGENTS.md` is ≤ 100, `grep -cx '@AGENTS.md' CLAUDE.md` prints `1`, and each dropped rule has a merged check.

### Task 21: P3 — agents read the KB (K2, M8 part 1)
- [ ] `researcher`, `doc-catalog`, `doc-curator`, `CLAUDE.md` and `AGENTS.md` point at `docs/kb/`, not at `docs/specs/` or `docs/_archive/`.
- [ ] `docs/README.md` gets the generated catalog, with the KB and the ADRs. Live docs keep their fields and gain `id`, `type`,
  `diataxis`, `see_also`. Settle `modules`: paths in nodes, module names in live docs today.
- [ ] The variant removes `docs/specs/` and `docs/_archive/`, so the gate measures the docs as Task 24 leaves them. It does **not** measure
  the code comments: Task 23 rewrites them after P3, so in the P3 arm 1,634 lines still cite specs that are gone. The report says so.
- [ ] Until Task 23, those ids must still lead somewhere. The nodes list them in `aliases` as `SPEC-02/R6`, while comments may write
  `SPEC-02 R6`: tell `researcher` to search `docs/kb/` for the first form. `dropped` items and a bare `SPEC-19` have no alias.
- **Ready when** all three hold:
  - `cargo xtask kb catalog --check` exits 0;
  - `grep -l 'docs/kb' AGENTS.md .claude/agents/researcher.md .claude/agents/doc-catalog.md .claude/skills/doc-curator/SKILL.md` prints all
    4 names, and `CLAUDE.md` imports the first;
  - `grep -rnE 'docs/specs|_archive' CLAUDE.md AGENTS.md .claude docs/README.md` prints nothing. Alone it proves only absence.

## Phase 5 — After the baseline

### Task 22: Change gate, once per package (maintainer runs it)
**C:** it compares against the baseline. 30 tasks × 5 trials × 2 arms = 300 runs per package, unless decision 13 changes the design.
- [ ] Before the cost is shown: both arms name the same base commit, and the leak check (Task 1) ran again on this package.
- [ ] An agent shows the cost. The maintainer approves and runs it. The statistics script gives the verdict; the secondary metrics are judged apart.
- [ ] *Better* → merge. *Worse*, or a regression in a secondary metric → do not merge; split the package. *Inconclusive* → decision 5.
  Expect it often: 20 tasks × 5 trials detect only about +17 points (design §7.2), and 30 × 5 about +14 to +15 (an estimate, see
  "What each size can see").
- [ ] P2 also needs every task kind approved (decision 14), and the design's own condition for S2 met (§7.7).
- **Done when:** the package PR shows verdict, interval, variant commits and cost, and is merged or closed.

### Task 23: M7 — rewrite the comments
**C:** node ids help only after P3. Today 1,634 lines in 96 source files cite `SPEC-NN`; tests cite it too.
- [ ] Run the script per module group, one PR each. Fix the listed references by hand; strings go in their own PR. No behaviour change.
- **Done when:** `grep -rE 'SPEC-[0-9]{2}' relativist-core relativist-cli --include='*.rs' | wc -l` prints `0` (1,818 today), or the PR gives a reason for each one left.

### Task 24: M8 — remove the old corpus
**C:** needs P3's verdict to be *better* or *inconclusive*, never *worse*.
- [ ] `git ls-remote --tags origin sdd-archive-2026-12` prints a line (it does today).
- [ ] PR 1 fixes the links in the root docs, `CODEOWNERS` and 15 live docs. PR 2 deletes, and takes `docs/_archive` out of the
  frozen-paths check. Article manifests keep dead links: add a line in `docs/kb/README.md` that points to the tag.
- **Done when:** `test ! -d docs/specs && test ! -d docs/_archive && echo gone` prints `gone`, and CI is green.

### Task 25: Close the wave
**C:** last in each of the two waves. Update `docs/current-phase.md`; close the issues of #63–#67 that the wave finished, with links to their PRs.
M7 (#66) stays open while it has no date, and so does its epic (#57).
- **Done when:** the exit checks of design §8 hold: for W3a, a first verdict and the site live; for W3b, no specs in the tree.

## Where the design and the repo disagree

| Design says | The repo or the docs show | This plan does |
|---|---|---|
| H3: extend `.claudeignore` | the file has no effect in Claude Code | a `Read` deny rule (19) |
| K6: `CLAUDE.md` points at `AGENTS.md`; the first ADR records the standard | a pointer is not read; ADRs 0001 and 0002 exist | an import (20); ADR 0003 (14) |
| K2 check: `kb build && git diff --exit-code docs/README.md` | `kb build` never writes that file: it always passes | `kb catalog --check` (9) |
| M4: one PR per cluster; M5: ~60 questions in all | the data cluster has 233 requirements; the pilot used 30 for one cluster | small PRs, ≥10 questions per cluster |
| Live knowledge ≤ ~40k words | at the pilot's 30% ratio the nodes alone reach ~63k | report the size; do not cut facts to fit |
| "Merge is always the maintainer's" (§7.0) | this plan first let `develop` merge on green CI and an independent review | open: decision 11. The design's rule holds until he answers |
| Live docs become KB nodes; K4, H4 and Q7 | no slice owns the first; no wave has the others | H4 in P2, part of Q7 in 13; the rest needs issues |

## Assumptions to confirm

| # | Assumption | How to confirm | Blocks |
|---|---|---|---|
| 1 | A newer WSL2 kernel has `CONFIG_NFT_FIB_INET` | the command in Task 5, after the update | 6 |
| 2 | The images of a copied task build with the variant inside | one copied task under Docker, with no model | 6 |
| 3 | The control agent reads `CLAUDE.md` or `AGENTS.md` | its docs, then the pilot's logs | 22 |
| 4 | `Read` deny rules work in the campaign's non-interactive runs | a run whose log shows a denied read | 19 |
| 5 | A newer harness makes sense on old task trees | list the paths it names that each tree lacks | 7, 22 (each package) |
| 6 | 300 runs fit the budget, the disk and the machine's time | the pilot's table | 7, 22 |
| 7 | A maintained plugin handles `[[id]]` links | npm search | 11 |
| 8 | Pages can deploy from `develop` while `main` is the default | environment settings, first deploy | 12 |
| 9 | The agent cost per spec is affordable (the pilot recorded reading tokens, not writing cost) | the SPEC-04 PR | 16 |
| 10 | No doc laid over an old task tree reveals that task's fix | the leak check in Task 1, again for each package | 7, 22 |
