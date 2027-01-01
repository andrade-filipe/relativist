---
type: fact
description: "DISC-012 v2 recommends a 5-layer encode→reduce→decode design (~1900 LoC); the current specs it bears on are SPEC-27 (encoder/decoder API) and SPEC-25 (recipe generation), not SPEC-22/SPEC-23 as the theory bridge says."
sources: [{ resource: "90037db:docs/theory-bridge.md#L150-L183" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Source: `discussoes\exploracoes\DISC-012-v2-job-submission-encoding-decoding.md`.

It covers 3 pain points (giant net, no decode, only Church); 8 options (A-H, including HVM as encoder); the encode→reduce→decode contract; an HVM/Bend viability investigation; the v2 recommendation in 5 layers (~1900 LoC); and a pure Lambda Calculus PoC (REF-005).

`docs/theory-bridge.md` says it informs SPEC-22 (job submission), SPEC-23 (encoding pipeline) and SPEC-25 (recipe generation). The first two labels are stale: in `docs/specs`, SPEC-22 is Arena Management and Memory Efficiency and SPEC-23 is Compact Memory Representation. SPEC-25 is still Recipe-Based Distributed Generation. The spec that lists DISC-012 v2 under "Discussions consumed" is SPEC-27 (Encoder/Decoder Trait API and Problem Registry).
