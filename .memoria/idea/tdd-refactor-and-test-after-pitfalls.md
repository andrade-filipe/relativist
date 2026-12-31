---
type: idea
description: "Skipping refactor decays the design and tests written after the code only confirm it; for untested legacy code, write characterization tests first."
serve_quando: ["Tests pass but the code is getting worse, tests were written afterwards, or I must change untested legacy code."]
sources: [{ resource: "90037db:.claude/skills/beck-tdd-pattern-family/SKILL.md#L130-L151" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Refactor skipped:** shipping once green lets design quality decay; refactoring is where design feedback becomes structural improvement. It needs named moves (Fowler's catalog or equivalent, `fowler-refactor-mechanics-family`), or it degenerates into ad-hoc tweaking.
- **Test-after-development:** loses the design pressure, since tests confirm what was built instead of shaping it.
- **Legacy code:** TDD presupposes a seam. Write characterization tests first (`feathers-characterization-tests-first`), then TDD inside the rescued area. The same applies when post-hoc tests are unavoidable.

The source skill keeps provenance and classification in `composition.yaml` and compliance badges in `badges-draft.yaml`, a draft with architect sign-off pending.
