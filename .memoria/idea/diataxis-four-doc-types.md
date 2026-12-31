---
type: idea
description: "Before writing a user page, pick one Diátaxis type: tutorial (lesson), how-to (recipe), reference (dictionary) or explanation (discussion)."
serve_quando: ["My user documentation mixes lessons, recipes, lookup tables and explanations, readers get lost and cannot find what they need."]
sources: [{ resource: "90037db:.claude/skills/awesome-copilot-documentation-writer/SKILL.md#L1-L22,L23-L68" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:13Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Type | Oriented to | Is |
|---|---|---|
| Tutorial | learning: practical steps that take a newcomer to success | a lesson |
| How-to | a problem: steps to solve it | a recipe |
| Reference | information: technical description of the machinery | a dictionary |
| Explanation | understanding a topic | a discussion |

Principles: clear, unambiguous language; accurate, current code snippets; every document helps a specific user do a specific task; consistent tone and terms.

Applies to READMEs, API, CLI and library docs, and onboarding material. Not for generating code, summarizing docs without user-facing output, or changelog and commit messages.

Source: https://diataxis.fr/; `skills/documentation-writer/SKILL.md` from https://github.com/github/awesome-copilot (GitHub and community contributors, MIT).
