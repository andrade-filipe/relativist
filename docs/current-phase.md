---
title: Current phase
summary: Where the professional-standard work stands, wave by wave - what is in, what is missing, what waits for the maintainer.
keywords: [current phase, status, waves, W0, W1, W2, W3, evals, harness, baseline, plan]
modules: []
specs: []
audience: [contributor, llm, maintainer]
status: reference
updated: 2026-12-30
---

# Current phase

Relativist is the pilot for a professional way of building software with AI agents. The work goes in waves, W0 to W7;
the [design](superpowers/specs/2026-12-17-padrao-profissional-design.md) says why, and §8 lists every wave.

**On 2026-12-25 we are at the end of W2, and the part of W3 that agents do not read is going in.** Everything below is on `develop`, and reaches `main` in one pull
request that only the maintainer merges. The last release is v0.23.0 (2026-06-26).

| Wave | In | Missing |
|---|---|---|
| **W0 — Repair** ([plan](superpowers/plans/2026-12-17-w0-repair-and-unblock.md)) | default log filter (#36), TCP connect timeout (#39), vulnerable dependencies (#42), Extended Tests revived (#46) | nothing on `develop`; the scheduled Extended Tests stay red until `main` gets the fix |
| **W1 — Upstream and paved road** ([plan](superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md)) | cargo-deny and pinned Actions (#48), issue forms (#49), intake gate (#50), shared CI with nextest and semgrep (#53), [release model](adr/0002-release-model.md) designed (#51), changelog backfill (#70), the public [`.github`](https://github.com/andrade-filipe/.github) repo and the [roadmap Project](https://github.com/users/andrade-filipe/projects/6) | the maintainer steps in #62; the backlog migration (#52); the lines about the issue, the AI cost and the author's own reading in the pull request template (Q11) |
| **W2 — Evals foundation** ([plan](superpowers/plans/2026-12-19-w2-evals-foundation.md)) | Criterion benches (#69), coverage delta (#71), mutation testing on the diff (#74), `cargo xtask kb` (#73) with [ADR 0001](adr/0001-kb-graph-adopt-or-build.md) (#40), the first 26 [knowledge-base nodes](kb/README.md) (#45); in the private eval repo, the campaign format, the statistics, 35 validated tasks and the campaign files | the pilot and the baseline run |
| **W3 — First harness changes** ([plan](superpowers/plans/2026-12-24-w3-first-harness-changes.md)), in two parts (W3a, then W3b) | semgrep rules for the core and the crates (#91, #99), a knowledge-base check that blocks (#92), the catalog command (#101), the site built in CI but not published (#100) | the live site; ADR 0003 (#82); the verdict on the pilot's dropped rows; all of W3b. Two changes to what agents read (#93, #102) are written, and wait for the baseline and their own eval gate |

W4 to W7 (observability, autonomy, release, rollout) have not started as they were written. On 2026-12-30 the harness was
replaced by a small one, with autonomy first: [`AGENTS.md`](../AGENTS.md), one command that judges (`./check.sh`), and
three checks that let GitHub merge a pull request without a person ([setup](MAINTAINER-GITHUB-SETUP.md), §4.3). It takes
the place of #93 and #102.

## What waits for the maintainer

- Every pull request from `develop` to `main`, and when to cut the next release.
- #62: the first four items of the [checklist](MAINTAINER-GITHUB-SETUP.md#quick-checklist). CodeRabbit is on trial: it comments and blocks nothing.
- #52: which backlog items become issues.
- [ADR 0002](adr/0002-release-model.md): accept the release model.
- The knowledge-base pilot (#45): say whether the format is good enough to migrate the other specs.
- The baseline run: it spends tokens, so it needs an explicit OK with the cost shown first.

## How to read the plans

The plans are dated records, not live task lists: their checkboxes were not updated. This page and the
[open issues](https://github.com/andrade-filipe/relativist/issues) say what is done. An issue closes when its fix reaches
the default branch; that was `main` until 2026-12-30, so some open ones are already solved on `develop`. Whoever closes a
wave updates this page.
