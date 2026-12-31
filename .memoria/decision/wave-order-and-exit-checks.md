---
type: decision
description: "Waves run W0 repair, W1 upstream, W2 evals and baseline, W3a/W3b, W4 observability, W5 autonomy, W6 release, W7 rollout; no harness change before the baseline was the rule until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L456-L474" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Wave order from the professional-standard design (§8). Dependencies first; each wave ends with a measurable change against the §3 baseline.

| Wave | Slices | Why here | Exit check |
|---|---|---|---|
| W0 repair | U0, Q0, Q1, C1, O0 | real vulnerabilities, dead test tier, logging bug and missing connect timeout would trip every later gate | `cargo deny check advisories` clean except documented ignores; Extended Tests green; lib test step measured on CI |
| W1 upstream, paved road, shaping decisions | U1–U5, U7 (Epics + open TASKs), U8, C2, C3, Q2, Q3, Q6 (informative), Q9, Q10, Q11, S1; release model (C4 design), agent identity | backlog moves to issues and later rules are fixed | findings and backlog are Project issues; CodeRabbit reviews a PR; no admin bypass needed |
| W2 evals + baseline | E1, E3, E3b, E4, E5 (authoring), E6, E8, E7 (2 adapters), Q4, Q5 (informative), K0, K1 (report mode), M0, M1, SDD pilot M2–M3; then **one approved baseline run** on ≥30 tasks | premise 2: no harness change before the current harness has a number | 30 validated tasks; a baseline result file |
| W3a first harness changes, each gated | K6, H1–H3, S2, S3, `kb check` in CI (part of K2), K3 (Starlight site on new nodes), campaign files (part of E9) | measured against W2; split from W3b by the maintainer on 2026-12-24 for an earlier verdict | first *better / worse / inconclusive* verdict; site live |
| W3b specs leave the tree | M4, M5, needed part of M6, M8, rest of K2; SPEC-04 first | migration alone is 22 PRs, gated after W3a; M7, rest of M6, E9 drift and rotation runs have no date | specs retired from the tree |
| W4 observability | O1, O2, then O3, O4, B1 once O2 measured the backend's real cost | system and agents become visible | dashboards for BSP and agent cost |
| W5 autonomy, first rung | U6, U9, E2, K7, first rung of §9 (dependency bumps), deferred items whose trigger fired | needs W2–W4 | dependency bumps merge on green gates without the maintainer touching them |
| W6 release | C4 (build), C5, C6, C7 decision, SEC1–SEC3 | professional release once gates exist | signed release with SBOM and provenance |
| W7 rollout | apply the `.github` standard to other repos (label/Project sync, PR-Agent on private repos) | only after the pilot has numbers | each repo has its pillar table in `AGENTS.md` |

W0–W1 cost no model tokens beyond the implementing agent sessions. W2's baseline is the first paid (or subscription) eval run and needs the maintainer's OK.

A harness change having to wait for the baseline and pass the evals gate (premise 2, W3a) was the rule until 2026-12, when it was retired; a harness change now merges into `develop` like any other, once the required checks and an automatic review pass.
