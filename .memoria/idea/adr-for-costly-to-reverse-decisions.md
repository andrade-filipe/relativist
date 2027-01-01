---
type: idea
description: "Partly out of date, open the note: Record an expensive-to-reverse choice as a numbered ADR (status, date, context, decision, rejected alternatives, consequences), and supersede old ADRs instead of deleting them."
serve_quando: ["I made a choice that is expensive to reverse and do not want someone reopening it later."]
sources: [{ resource: "90037db:.claude/skills/addyosmani-documentation-adrs/SKILL.md#L17-L104" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** ADRs live in `docs/adr/` with four-digit numbers (knowledge-base decisions in `docs/kb/decision/`), not in `docs/decisions/` (`docs/adr/0001-kb-graph-adopt-or-build.md`).

Code shows what was built; an ADR keeps why, the constraints, trade-offs and alternatives, for future humans and agents.

**Write one for:** a framework, library or major dependency; a data model or database schema; an authentication strategy; an API architecture (REST, GraphQL, tRPC); build tools, hosting or infrastructure; anything expensive to reverse.

**Template** (stored in `docs/decisions/`, numbered sequentially): `# ADR-001: <decision>`, then Status (Accepted | Superseded by ADR-XXX | Deprecated), Date, Context (requirements and limits), Decision, Alternatives Considered (each with pros, cons and why rejected), Consequences.

**Lifecycle:** PROPOSED → ACCEPTED → SUPERSEDED or DEPRECATED. Never delete old ADRs; a changed decision gets a new one that references and supersedes the old.

**Documentation also pays off when:** choosing between competing approaches, adding or changing a public API, shipping user-facing behaviour, onboarding people or agents, or explaining the same thing repeatedly. Do not document obvious code, restate code in comments, or write docs for throwaway prototypes.

Source skill: `.claude/skills/addyosmani-documentation-adrs/SKILL.md`.
