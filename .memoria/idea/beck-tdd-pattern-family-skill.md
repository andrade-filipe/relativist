---
type: idea
description: "Beck's TDD patterns as a rubric: pick Fake It, Triangulation or Obvious Implementation per test, keep a test list, take small steps."
serve_quando: ["I must write the failing test first but do not know which test comes next, how small the step should be, or whether TDD fits here."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L1-L26" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:16Z" }
---
- proven-by: [check](../fonte/conferencia.md)

For the current test, pick the strategy the situation demands, from five families:
- red-green-refactor cycle;
- implementation strategies: Fake It Till You Make It, Triangulation, Obvious Implementation;
- rhythm: Baby Steps, One Step Test, Child Test;
- test organization: Test List, Isolated Test, Assert First;
- the test list as externalized working memory.

Use it for test-first work on greenfield code, a new feature on tested code, or a regression.

Do not start with it when:
- the specification is unclear: do design first (`design-first-discipline`);
- legacy code has no tests: write characterization tests first (`feathers-characterization-tests-first`);
- the question is "what's the right design?": TDD verifies a chosen design, it does not surface the right problem.

Source: `.claude/skills/beck-tdd-pattern-family/SKILL.md`, an original distillation (CC-BY-4.0) of Kent Beck, *Test-Driven Development: By Example*, Addison-Wesley Professional, 2002 (https://www.pearson.com/en-us/subject-catalog/p/test-driven-development-by-example/P200000009421); the pattern names and cycle vocabulary are Beck's.
