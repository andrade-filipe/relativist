---
type: fact
description: "SparseNet (D-009) only covers the allocation-overflow case; HVM2-style bit-packed ports are SPEC-23 Draft with a large touch surface."
sources: [{ resource: "90037db:docs/roadmap.md#L48-L91" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

SparseNet is a `HashMap`-backed alternative representation that saves memory when allocation would overflow (D-009 / SPEC-22). Bit-packed ports (32-bit word = 1 agent + 3 ports, as in HVM2) are not shipped: BRIEF-20260415-v2-tier5-codebase identified 225 `PortRef` call sites.
