---
type: decision
description: "Maintainer split W3 on 2026-12-24: W3a ends with a first verdict and live site, W3b with specs out of the tree; 18, 23 and more are postponed."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L19-L69,L124-L153" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **W3a:** tasks 1–8, 10–14, 19, 20 and the gates of P1 and P2.
- **W3b:** tasks 9, 15, 16, 21, 24 and the gate of P3. Starts with SPEC-04; the rest of 16 is decided after.
- **Postponed, no date:** 18, 23, the part of 17 W3b does not need, and the weekly drift and monthly rotation of task 4. So 24 no longer waits for 23, and 21 waits only for the kept part of 17.

Why: the first verdict and the live site come sooner, task 16 alone is 22 PRs, and M7 can wait because node aliases keep most old ids resolvable. Price: "specs retired from the tree" moves from the W3 exit check (design §8) to W3b, so the design changes. Rejected: one wave.

Order: start with 1, 5 and 8; task 2 starts once the first 20 eval tasks are merged (still in validation on 2026-12-24).

```
W3a   1 → 3 → 4 → 6 pilot → 7 BASELINE → 22(P1) → 22(P2) → 25
      (5 and first 20 tasks before 6; 2 before 7)
      any time: 8, 10, 11 → 12, 13, 14       on branches meanwhile: 19 → 20
W3b   15 → 16 (kept part of 17 alongside) → 21 → 22(P3) → 24 → 25
      any time: 9
```
