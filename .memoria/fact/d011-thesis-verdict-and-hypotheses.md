---
type: fact
description: "The baseline is judged defensible for the TCC: H1–H3 supported, H4 deferred to a real LAN, H5 inconclusive."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L224-L261" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:12Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Analyst: Claude Opus 4.7, at the user's request, 2026-05-05; adversarial posture (each surprising number tied to code or a published spec/argument). v1 of the analysis (2026-05-04) used the d011-final baseline; the revision added post-D-012 data.

**Defensible.** RF-04/05/07 closed by D-012; RF-01 (transport CPU cost), RF-02 (condup floor) and RF-06 (negative scaling) are explainable. The analysis says all three are shared with v1, although RF-01 is itself the v2-vs-v1 gap.

| Hypothesis | Status | Evidence |
|---|---|---|
| H1 confluence preserves determinism (ARG-001) | confirmed | 32/32 distributed `all_correct=true`, isomorphic to sequential |
| H2 IC viable for distributed reduction | confirmed, regime caveat | 400 datapoints correct; the question is wall time, not feasibility |
| H3 wire format v2 cuts network volume | supported | 42% fewer bytes per round |
| H4 c_o/c_r breaks even at enough W | deferred | localhost gives a ~156 MB/s crossover; needs real LAN |
| H5 per-round overhead sublinear in W | inconclusive | RF-06 blocks measurement; needs multi-host LAN |
