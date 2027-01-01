---
title: Current phase
summary: Where the professional-standard work stands, wave by wave - what is in, what is missing, what waits for the maintainer.
keywords: [current phase, status, waves, W0, W1, W2, W3, evals, harness, baseline, plan]
modules: []
specs: []
audience: [contributor, llm, maintainer]
status: reference
updated: 2027-01-01
---

# Current phase

Relativist is the pilot for a professional way of building software with AI agents. The work goes in waves, W0 to W7;
the [design](superpowers/specs/2026-12-17-padrao-profissional-design.md) says why, and §8 lists every wave.

**On 2026-12-25 we were at the end of W2, and the part of W3 that agents do not read was going in.** Everything below is on
`develop`, and on `main` since 2027-01-01 (#159). The last release is v0.23.1 (2027-01-01).

| Wave | In | Missing |
|---|---|---|
| **W0 — Repair** ([plan](superpowers/plans/2026-12-17-w0-repair-and-unblock.md)) | default log filter (#36), TCP connect timeout (#39), vulnerable dependencies (#42), Extended Tests revived (#46) | nothing: `main` has the fix of the scheduled Extended Tests since #80 |
| **W1 — Upstream and paved road** ([plan](superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md)) | cargo-deny and pinned Actions (#48), issue forms (#49), intake gate (#50), shared CI with nextest and semgrep (#53), [release model](adr/0002-release-model.md) designed (#51), changelog backfill (#70), the public [`.github`](https://github.com/andrade-filipe/.github) repo and the [roadmap Project](https://github.com/users/andrade-filipe/projects/6) | nothing: #62 and #52 closed without being done, because the small harness (#110) made them unnecessary. The old backlog stays in `docs/_archive/backlog/` |
| **W2 — Evals foundation** ([plan](superpowers/plans/2026-12-19-w2-evals-foundation.md)) | Criterion benches (#69), coverage delta (#71), mutation testing on the diff (#74), `cargo xtask kb` (#73) with [ADR 0001](adr/0001-kb-graph-adopt-or-build.md) (#40), the first 26 [knowledge-base nodes](kb/README.md) (#45); in the private eval repo, the campaign format, the statistics, 35 validated tasks and the campaign files | the pilot and the baseline run |
| **W3 — First harness changes** ([plan](superpowers/plans/2026-12-24-w3-first-harness-changes.md)), in two parts (W3a, then W3b) | semgrep rules for the core and the crates (#91, #99), a knowledge-base check that blocks (#92), the catalog command (#101), the site built in CI but not published (#100) | the live site; the verdict on the pilot's dropped rows; W3b, tracked in #57 by #63, #64, #67 and the part of #65 that was kept. M7 (#66) is postponed with no date. #82, #93 and #102 closed without a merge: #110 replaced them |

W4 to W7 (observability, autonomy, release, rollout) have not started as they were written. On 2026-12-30 the harness was
replaced by a small one, with autonomy first: [`AGENTS.md`](../AGENTS.md), one command that judges (`./check.sh`), and
three checks that let GitHub merge a pull request without a person ([setup](MAINTAINER-GITHUB-SETUP.md), §4.3). It takes
the place of #93 and #102.

## What waits for the maintainer

- Every pull request from `develop` to `main`, and when to cut the next release.
- [ADR 0002](adr/0002-release-model.md): accept the release model.
- The verdict on the 7 rows that the knowledge-base pilot dropped (`grep ',dropped,' docs/kb/_migration/ledger.csv`). The node
  format was approved on 2026-12-18, but the migration of the other specs (#63) waits for this.
- The baseline run: it spends tokens, so it needs an explicit OK with the cost shown first.

## How to read the plans

The plans are dated records, not live task lists: their checkboxes were not updated. This page and the
[open issues](https://github.com/andrade-filipe/relativist/issues) say what is done. An issue closes when its fix reaches
the default branch, which was `main` before `AGENTS.md`. Whoever closes a wave updates this page.
