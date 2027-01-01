---
type: idea
description: "Keep an append-only test list, isolate every test, and write the assertion first; otherwise the suite looks like coverage but is no safety net."
serve_quando: ["My tests depend on order or shared state, read awkwardly, or side ideas keep derailing the current cycle."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L51-L70,L71-L99,L130-L151" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Test List:** at the start of a feature, write the tests you know you need. It is append-only working memory: edge cases, error paths and related behaviors that come up mid-cycle go on the list instead of derailing the loop. It shrinks as tests go green, and reading it is reading the feature's scope.
- **Isolated Test:** each test sets up its own fixtures, exercises, asserts and tears down, with no shared mutable global and no dependence on order or another test's state. A failure then points at one behavior, the suite can run in parallel, and refactors do not cause unrelated breaks. A test B that passes only because A ran first defeats the safety net.
- **Assert First:** write the assertion, then work back to the setup, so the test declares its observable outcome before setup ceremony tangles it. When a test reads awkwardly, use this on the next one and consider renaming or restructuring (with ubiquitous language, `evans-ubiquitous-language`).
