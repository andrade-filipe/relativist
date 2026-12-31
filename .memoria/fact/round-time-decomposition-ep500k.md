---
type: fact
description: "On ep_annihilation_con 500k w=1 the wire is the localhost bottleneck: network 0.39 s of a 0.46 s wall (~85%), compute 0.10 s, merge 0.04 s."
sources: [{ resource: "90037db:README.md#L139-L192" }, { resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L12-L37,L163-L178" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Canonical v2 baseline, round 0: wall 0.460 s, network 0.392 s, compute 0.101 s (wire is 4× compute), merge ~0.04 s.

The wire dominates (~85% of round time) even on Docker localhost. Phase 3 LAN is meant to show how much further it grows on real cabling.

Pitfall: the sources write wall = compute + network + merge, but the three add to ~0.53 s, above the 0.46 s wall. Do not treat them as strictly additive slices.

With these columns the empirical chapter can quantify c_o / c_r per component instead of as one black-box estimate.
