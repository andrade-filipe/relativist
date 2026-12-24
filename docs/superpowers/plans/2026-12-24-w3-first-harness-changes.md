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
| 2 | 10 more eval tasks (E3b) | A | agent | the first 20 merged | 2 PRs (private), 5 tasks each |
| 3 | Two adapters, ready but not run (E7) | A | approval | 1 | 1 PR (private), ~150 lines |
| 4 | Campaign files: pilot, baseline, cadence (E9) | A | approval | 1, 3 | 1 PR (private), ~120 lines |
| 5 | Kernel that supports the network isolation | A | human | — | no PR |
| 6 | Pilot: 3 tasks × 1 trial × 2 cells | A | human | 1, 3, 4, 5 | 6 runs |
| 7 | Baseline of the current harness | A | human | 2, 6 | ≥30 tasks × trials × 2 cells |
| 8 | Close M3: verdict on the 7 dropped rows | A | human | — | 7 rows, 1 small PR |
| 9 | Catalog generator, tool only (K2) | A | agent | — | 1 PR, ~300 lines |
| 10 | `kb check --strict` in CI (K2) | A | approval | — | 1 PR, ~10 lines |
| 11 | Site builds in CI (K3) | A | agent | — | 1 PR, ~250 lines + lockfile |
| 12 | Site published (K3) | A | approval | 11 | 1 PR, ~60 lines |
| 13 | Checks for the "must" rules (H2) | A | agent | rules table | 4 PRs, ≤150 lines each |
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
| 24 | Remove the old corpus (M8 part 2) | C | approval | 23, P3 merged | 2 PRs, almost all deletions |
| 25 | Close the wave | C | agent | all | 1 PR, ~20 lines |

**Order of execution.** Start with 1, 2, 5 and 8.

```
eval line:   1 ─▶ 3 ─▶ 4 ─▶ 6 pilot ─▶ 7 BASELINE ─▶ 22(P1) ─▶ 22(P2) ─▶ 22(P3) ─▶ 23 ─▶ 24 ─▶ 25
             (5 before 6; 2 before 7)
KB line:     8 ─▶ 15 ─▶ 16, with 17 and 18 next to it ─▶ 21
any time:    9 · 10 · 11 ─▶ 12 · 13 · 14          on branches meanwhile: 19 ─▶ 20 ─▶ 21
```

## What only the maintainer decides

| # | Decision | Default in this plan |
|---|---|---|
| 1 | Accept or reject the 7 `dropped` rows of the pilot (Task 8) | none: Tasks 15–18 and 21 wait |
| 2 | The pilot, then the baseline: one OK each, with the cost shown (Tasks 6, 7) | none: nothing paid runs without it |
| 3 | Trials per task | 5, the same in the baseline and the change gate |
| 4 | Three packages, or one campaign per slice | three: cheaper, but *worse* does not say which part did it |
| 5 | What an *inconclusive* verdict allows; fix it **before** the first gate | merge if no secondary metric shows a regression |
| 6 | Budget of agent sessions for M4 and M5 | approve one PR (SPEC-04), read its cost, then the rest |
| 7 | When a new check blocks (Tasks 10, 13) | at once if it finds nothing today (`.semgrep/` always blocks); `kb check` after a few green weeks (P9) |
| 8 | Publishing the site, and from which branch (Task 12) | from `develop`, after he sees the local build |
| 9 | Where decisions live | project and process in `docs/adr/`; engine design in `docs/kb/decision/` |
| 10 | H1: archive folder or delete | delete: git history and the tag `sdd-archive-2026-12` keep the files |
| 11 | Every merge | `develop`: green CI and an independent review. `main`: only by him |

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
5. A check that passes because it looked at nothing → each check must fail on a seeded bad case. *(9–13)*

## Phase 1 — Eval line

### Task 1: The harness as a campaign variant (private repo)
**A:** eval tooling only. **Problem:** a task starts from an old commit, so it carries the harness of that commit. A W3
change would reach no task, and two tasks could run under different harnesses.
- [ ] A variant = a list of paths, the commit they come from, and the paths to **remove** (P1 and P3 delete files).
- [ ] The campaign lays the variant over the task tree before the agent starts. The baseline is a variant too: the
  `develop` harness at a recorded commit, on **every** task.
- [ ] The list includes the docs the harness points to, or the pointers dangle. A missing path or commit stops the campaign.
- [ ] Each run records the variant name and commit.
- **Done when:** the private test suite passes with cases for add, replace, remove and missing path; no
model runs. A second agent applies two variants to one task and compares the trees.

### Task 2: E3b — ten more tasks (private repo)
**A:** eval content only. Built and validated like the first 20, with no model. Prefer commits under 200 lines, in modules not covered yet.
- **Done when:** the validator passes three times on each new task with the same result, and ≥30 tasks are valid.

### Task 3: E7 — two adapters, ready but not run (private repo)
**A:** eval tooling only. Claude Code (built into Harbor) and the control (mini-swe-agent), versions pinned.
- [ ] No model call here. The pilot is the first real call, so it replaces the design's separate smoke run.
- [ ] Write down which instruction files each harness reads. A control that reads none measures drift, not a package.
- **Done when:** a dry run lists both cells with pinned versions and starts nothing.

### Task 4: E9 — campaign files (private repo)
**A:** files that describe runs and start nothing.
- [ ] `pilot` (6 runs), `baseline`, `change-gate` (≥30 tasks, 5 trials, two arms interleaved), weekly drift (control only),
  monthly rotation. A nightly smoke only with a local model.
- **Done when:** `uv run shared/campaign.py dry-run <file>` prints the table, and exits 2 (blocked) for every paid cell without approval.

### Task 5: Kernel precondition (maintainer)
**A:** machine setup. The current WSL2 kernel (6.6.87.2) lacks `CONFIG_NFT_FIB_INET`, so Harbor on Docker refuses the network
isolation. A newer kernel is the likely fix. Running without isolation is not a fallback.
- **Done when:** `zcat /proc/config.gz | grep CONFIG_NFT_FIB_INET` prints `=m` or `=y`, and an isolated task starts, with no model in it.

### Task 6: Pilot (maintainer runs it)
**A:** changes no file agents read.
- [ ] An agent prepares one message: command, 6 runs, estimated cost, spend cap. The maintainer approves and types the command.
- [ ] An agent reports cost, time and disk per run, projected to the baseline and to one gate.
- **Done when:** 6 of 6 runs have a result and that table exists. A tooling failure means: fix, ask for a new OK, repeat.

### Task 7: Baseline (maintainer runs it)
**A:** it *is* the baseline. At the defaults: 30 tasks × 5 trials × 2 cells = 300 runs.
- [ ] Record the variant commit. Show the projected cost. The maintainer approves and starts it.
- **Done when:** a result with its interval exists for ≥30 tasks, and `docs/current-phase.md` gives the number, date and commit.

## Phase 2 — Knowledge Base

**Why A:** `CLAUDE.md` and the agent files do not point at `docs/kb/` today, and the baseline is pinned to a commit. The specs
stay until Task 24, so nothing is lost meanwhile.

### Task 8: Close M3 (maintainer)
**A:** a review. PR #45 records his approval of the node format (2026-12-18) and says the verdict on the `dropped` rows is still open.
- [ ] Read the rows from `grep ',dropped,' docs/kb/_migration/ledger.csv` (7 today). Agree, or say what must come back.
- [ ] An agent records the verdict and date in `pilot-report.md`, and restores any rejected fact.
- **Done when:** `grep -c 'M3 verdict on dropped rows' docs/kb/_migration/pilot-report.md` prints `1`.

### Task 9: K2 — catalog generator, tool only
**A:** it does not touch `docs/README.md`; Task 21 does. **Files:** `xtask/`.
- [ ] New `cargo xtask kb catalog [--check]` (today only `kb build` and `kb check` exist). It builds the catalog tables from
  the frontmatter and keeps the text outside its markers. `--check` exits 1 when the file differs.
- [ ] Fixtures: up to date, stale, missing `title` or `summary` (finding with `file:line`), no docs (status `empty`, not `ok`).
- **Done when:** `cargo test -p xtask` passes, with a stale fixture that makes `--check` exit 1.

### Task 10: K2 — `kb check --strict` in CI
**A:** a CI rule. The tree is clean today: `kb: ok nodes=26 edges=264 errors=0 warnings=0`.
- [ ] Add `--strict` in `ci.yml`. Then run `cargo test -p relativist-core --test spec22_streaming_no_recycle`: it reads that file.
- **Done when:** job `Knowledge base (xtask kb)` is green on the PR and red on a throwaway commit with a broken link.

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

**Done when,** for each PR (SPEC-04 as example; both commands pass on the pilot specs):
```bash
cargo xtask kb check --strict    # expected: "kb: ok … errors=0 …", exit 0
comm -23 <(grep -oE '\*\*R[0-9]+[a-z]*' docs/specs/SPEC-04-partition.md | tr -d '*' | sort -u) \
         <(awk -F, '$1=="SPEC-04"{print $2}' docs/kb/_migration/ledger.csv | sort -u)   # expected: no output
```
For each cluster: KB accuracy ≥ old accuracy, with fewer tokens read; both in the PR body. The verifier reads every `dropped`
row and a third of the nodes against the code.

### Task 17: M6 — decisions still in force
**A:** no agent file points at `docs/adr/`. The archive has 1,150 files: search it, never read it whole.
- [ ] PR 1: a candidate list (decision, source file, proof in today's code). The maintainer marks what stays.
- [ ] Next PRs: ≤5 short records each. Skip what a node already says. Cover the six code comments that point into `docs/_archive/`.
- **Done when:** every item marked "keep" in the list links to a file that exists (`lychee --offline <list>` exits 0).

### Task 18: M7 — the rewrite script
**A:** a tool; no source file changes yet. **Files:** `scripts/spec-refs.*` with tests.
- [ ] `SPEC-02 R6` becomes the node id, using `aliases`. Ranges, bare `SPEC-19`, `dropped` items and references inside
  strings are listed for a human, never guessed.
- [ ] Write the plain id (`invariant/port-linearity`), not tracey syntax: its spike moved to K8 and its ids need a dot.
- **Done when:** tests pass, and a dry run on `relativist-core/src` prints counts where rewritten + listed = total.

## Phase 3 — Other work that can merge now

### Task 13: H2 — checks for the "must" rules
**A:** CI only. Removing a rule from `CLAUDE.md`, correcting `CODING_STANDARDS.md` or adding an agent hook belongs to P2.
- [ ] Follow the [rules table](../specs/2026-12-24-claude-md-rules-to-checks.md), orders 1 to 4, one PR each: pure core and direction
  (S1, S2); frozen paths (F1); `SAFETY` comments and no `anyhow` (S4, S5); no print macros (L1).
- [ ] The later orders (core refactor, `unwrap`, test floor) get their own issues. They do not block this wave.
- **Done when:** `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .` exits 0, and each new check fails on a
  seeded bad example (link the red runs).

### Task 14: K6 — ADR 0003 records this standard
**A:** a record for humans. Context, the options of design §5, outcome, consequences; link the design, do not copy it.
- **Done when:** `grep -m1 '^status:' docs/adr/0003-professional-standard.md` prints `status: accepted`, after his OK.

## Phase 4 — The three packages (write on a branch now, merge only after Task 22)

Each is one draft PR titled `[do not merge: waits for the eval gate]` and one variant. The base arm of each gate is `develop`
with the earlier packages in it. **Why B → C:** all three change what agents read.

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
- [ ] Drop only the rules whose check has merged (Task 13), and link the rules table. H4: complete the draft's table of model limits.
- [ ] Fix the contradictions the rules table lists in `CLAUDE.md`, `CODING_STANDARDS.md` and `CONTRIBUTING.md`.
- **Ready when:** `wc -l < AGENTS.md` is ≤ 100, `grep -cx '@AGENTS.md' CLAUDE.md` prints `1`, and each dropped rule has a merged check.

### Task 21: P3 — agents read the KB (K2, M8 part 1)
- [ ] `researcher`, `doc-catalog`, `doc-curator`, `CLAUDE.md` and `AGENTS.md` point at `docs/kb/`, not at `docs/specs/` or `docs/_archive/`.
- [ ] `docs/README.md` gets the generated catalog, with the KB and the ADRs. Live docs keep their fields and gain `id`, `type`,
  `diataxis`, `see_also`. Settle `modules`: paths in nodes, module names in live docs today.
- [ ] The variant removes `docs/specs/` and `docs/_archive/`, so the gate measures the tree as Task 24 leaves it.
- **Ready when:** `cargo xtask kb catalog --check` exits 0, and `grep -rnE 'docs/specs|_archive' CLAUDE.md AGENTS.md .claude docs/README.md` prints nothing.

## Phase 5 — After the baseline

### Task 22: Change gate, once per package (maintainer runs it)
**C:** it compares against the baseline. 30 tasks × 5 trials × 2 arms = 300 runs per package.
- [ ] An agent shows the cost. The maintainer approves and runs it. The statistics script gives the verdict; the secondary metrics are judged apart.
- [ ] *Better* → merge. *Worse*, or a regression in a secondary metric → do not merge; split the package. *Inconclusive* → decision 5.
  Expect it often: 20 tasks × 5 trials detect only about +17 points (design §7.2).
- [ ] P2 also needs the process tasks (E5) approved, and passed by the default harness.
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
**C:** last. Update `docs/current-phase.md`; close #57 and #63–#67 with links to their PRs.
- **Done when:** the exit checks of design §8 hold: a first verdict, no specs in the tree, the site live.

## Where the design and the repo disagree

| Design says | The repo or the docs show | This plan does |
|---|---|---|
| H3: extend `.claudeignore` | the file has no effect in Claude Code | a `Read` deny rule (19) |
| K6: `CLAUDE.md` points at `AGENTS.md`; the first ADR records the standard | a pointer is not read; ADRs 0001 and 0002 exist | an import (20); ADR 0003 (14) |
| K2 check: `kb build && git diff --exit-code docs/README.md` | `kb build` never writes that file: it always passes | `kb catalog --check` (9) |
| M4: one PR per cluster; M5: ~60 questions in all | the data cluster has 233 requirements; the pilot used 30 for one cluster | small PRs, ≥10 questions per cluster |
| Live knowledge ≤ ~40k words | at the pilot's 30% ratio the nodes alone reach ~63k | report the size; do not cut facts to fit |
| Live docs become KB nodes; K4, H4 and Q7 | no slice owns the first; no wave has the others | H4 in P2, part of Q7 in 13; the rest needs issues |

## Assumptions to confirm

| # | Assumption | How to confirm | Blocks |
|---|---|---|---|
| 1 | A newer WSL2 kernel has `CONFIG_NFT_FIB_INET` | the command in Task 5, after the update | 6 |
| 2 | Harbor can lay files over a task tree before the agent starts | docs of the pinned version, then one task with no model | 1 |
| 3 | The control agent reads `CLAUDE.md` or `AGENTS.md` | its docs, then the pilot's logs | 22 |
| 4 | `Read` deny rules work in the campaign's non-interactive runs | a run whose log shows a denied read | 19 |
| 5 | A newer harness makes sense on old task trees | list the paths it names that each tree lacks | 7, 21 |
| 6 | 300 runs fit the budget, the disk and the machine's time | the pilot's table | 7, 22 |
| 7 | A maintained plugin handles `[[id]]` links | npm search | 11 |
| 8 | Pages can deploy from `develop` while `main` is the default | environment settings, first deploy | 12 |
| 9 | The agent cost per spec is affordable (the pilot recorded reading tokens, not writing cost) | the SPEC-04 PR | 16 |
