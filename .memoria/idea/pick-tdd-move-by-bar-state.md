---
type: idea
description: "Choose the next TDD move from bar state, uncertainty and step size: refactor on green; on red, write it, fake it, triangulate or shrink."
serve_quando: ["I am in the middle of a TDD cycle and don't know whether to code, fake, add a test, shrink or refactor."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L71-L99" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

TDD is not just "write a test, write the code"; it is picking the pattern that fits the current bar.

| State | Move |
|---|---|
| Green, refactor visible | Refactor with Fowler's catalog (`fowler-refactor-mechanics-family`); no new test |
| Red, right code obvious | Obvious Implementation |
| Red, code not obvious | Fake It, then queue a Triangulation test |
| Red, already faked once | Triangulation |
| Red for ten minutes | Baby Steps or Child Test |
| Next test unknown | Test List, then One Step Test (most knowledge, least risk) |
| Test reads awkwardly | Assert First on the next one; consider restructuring |
| Test depends on another's state | Isolate it |

The rubric narrows the choice but still needs judgment (the "Limitations" section of `dot-claude/skills/beck-tdd-pattern-family/SKILL.md`).
