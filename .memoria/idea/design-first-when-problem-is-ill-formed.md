---
type: idea
description: "TDD gives design feedback on a chosen design but cannot tell whether it is the right problem; with an unclear spec, design first, then TDD."
serve_quando: ["The spec is unclear and I am about to start writing tests to discover the design, or the next test depends on an undecided failure mode."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L71-L99,L100-L129,L130-L151" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The skill's stated position (§3.3 of its developer-fundamentals concept card) is `tests-as-design-feedback-companion`, not `tests-as-primary-design-tool`. It names the side on purpose, because silently picking one is itself the §3.3 anti-pattern.

- Tests do give design feedback: API friction, mock count, awkward assertions (`testing-as-design-feedback`).
- Tests do not decide what to build. A legitimate design step comes before TDD: Hickey, hammock-driven development (REF-0173); Dijkstra, testing shows presence, not absence, of bugs (REF-0151); Ousterhout, comments first (REF-0137); McConnell, pseudocode first (REF-0146). These IDs belong to the skill's own catalog.
- If the spec is unclear, the domain unfamiliar or the destination uncertain, use `design-first-discipline` first, then TDD inside the chosen design.
- `design-first-discipline` is the alternative-pair Technique covering the other side of the debate. Choosing it, and so not making TDD the primary design tool, is a defensible position.
- Using TDD as the main thinking tool for ill-formed problems is the anti-pattern `tdd-as-primary-thinking-tool-for-ill-formed-problems`.
- Someone who holds `tests-as-primary-design-tool` may find this too cautious, and should defend that choice.

Example: a test for a missing exchange rate needs a failure design first (exception, Result type or default rate). Decide that, then drive it with TDD.
