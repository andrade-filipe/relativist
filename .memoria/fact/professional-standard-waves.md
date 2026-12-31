---
type: fact
description: "On 2026-12-25 the W0–W7 programme was at the end of W2, plus the part of W3 agents do not read; W4–W7 not started."
sources: [{ resource: "90037db:docs/current-phase.md#L12-L43" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Relativist is the pilot for a professional way of building software with AI agents. Design: `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` (§8 lists every wave). Everything below is on `develop` and reaches `main` in one PR that only the maintainer merges. Last release: v0.23.0 (2026-06-26).

| Wave | In | Missing |
|---|---|---|
| W0 Repair (`docs/superpowers/plans/2026-12-17-w0-repair-and-unblock.md`) | default log filter (#36), TCP connect timeout (#39), vulnerable dependencies (#42), Extended Tests revived (#46) | nothing on `develop`; scheduled Extended Tests stay red until `main` gets the fix |
| W1 Upstream and paved road (`docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md`) | cargo-deny and pinned Actions (#48), issue forms (#49), intake gate (#50), shared CI with nextest and semgrep (#53), release model designed (#51, `docs/adr/0002-release-model.md`), changelog backfill (#70), public repo `andrade-filipe/.github`, roadmap Project (users/andrade-filipe/projects/6) | maintainer steps in #62; backlog migration (#52); PR template lines on the issue, AI cost and the author's own reading (Q11) |
| W2 Evals foundation (`docs/superpowers/plans/2026-12-19-w2-evals-foundation.md`) | Criterion benches (#69), coverage delta (#71), mutation testing on the diff (#74), `cargo xtask kb` (#73) with ADR 0001 adopt-or-build (#40), first 26 KB nodes (#45, `docs/kb/README.md`); in the private eval repo: campaign format, statistics, 35 validated tasks, campaign files | pilot and baseline run |
| W3 First harness changes (W3a, W3b) (`docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md`) | semgrep rules for core and crates (#91, #99), blocking KB check (#92), catalog command (#101), site built in CI, not published (#100) | live site; ADR 0003 (#82); verdict on the pilot's dropped rows; all of W3b. Two changes to what agents read (#93, #102) are written and wait for the baseline and their own eval gate |

W4–W7 (observability, autonomy, release, rollout) have not started.

The evals gate for harness changes was the rule until 2026-12; it is no longer required.
