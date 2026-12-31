---
type: fact
description: "Partly out of date, open the note: Open on 2026-12-25 (decision 13): approved design is 1,206 runs, recommended three interleaved arms is 516 but with more noise per task; tasks follow the approved one until the maintainer answers."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L124-L153" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A harness change to files such as AGENTS.md, CLAUDE.md or .claude/ does not merge like any other change, because it also needs the maintainer's approval as code owner (.github/CODEOWNERS, docs/MAINTAINER-GITHUB-SETUP.md §4.3).

- **A (approved, default):** 6 + 300 + 3 × 300 = 1,206 runs.
- **B:** same shape with 3 trials: 6 + 180 + 3 × 180 = 726.
- **C (recommended):** three interleaved arms in one campaign (baseline, P1, P1+P2), then P3 against its base, plus one control trial per task in each campaign: 6 + 270 + 180 + 60 = 516.

C fixes the question beforehand: "not worse by more than X points", X chosen by the maintainer, and compares tokens per run too, since P1 and P3 claim to save context. It is 43% of A's runs, and the first arm *is* the baseline, so nothing merges before it has a number.

The price of C:

- Fewer trials mean more noise per task, and design E9 (5 trials) changes.
- P1 and P2 must both be ready before the first campaign, so tasks 13, 19 and 20 move ahead of 7.
- C also needs decision 14 = A (the 5 process tasks enter the baseline), because P2 is in its first campaign.
- If P1 turns out *worse*, P2 needs a campaign of its own (210 runs more, control included).

No total above includes repeated gates, weekly drift or monthly rotation.

The plan's tasks are written for the approved design and change only after the maintainer answers. Waits: task 4 (baseline and gate files), 7, 22. Not 1, 2, 3, 5, 6. Ask before starting a waiting task; if it is next in line and there is still no answer, the default applies.

That a harness change must pass the evals gate before it merges was the rule until 2026-12; now it goes into `develop` like any other change, merged by GitHub once the required checks and an automatic review pass.
