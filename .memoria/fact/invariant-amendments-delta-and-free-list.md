---
type: fact
description: "Delta mode restates G1 over the net reconstructed at Global Normal Form (same guarantee), and the free-list relaxed I3 to I3′ and extended D4 to confine free-lists per partition."
sources: [{ resource: "90037db:docs/theory/invariants.md#L78-L92" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Delta mode (SPEC-19 R38):** under the stateful delta protocol the coordinator holds a `BorderGraph` rather than a fully merged net between rounds. G1 is restated over the reconstructed net at Global Normal Form. The guarantee is unchanged; only the intermediate representation differs.
- **Free-list (SPEC-22):** I3 was relaxed to I3′ to allow recycling freed AgentId slots, and D4 was extended to confine the free-list per partition.

Formal statements and proof obligations are in `docs/specs/SPEC-01-invariantes.md`. T4 and G1 come from `docs/theory/interaction-combinators.md`; where each layer is enforced is in `docs/architecture/overview.md`.
