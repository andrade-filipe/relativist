---
type: decision
description: "The default branch is `develop`: GitHub reads schedules, issue triggers and issue forms only from the default branch, and \"Closes #N\" only closes an issue there."
sources: [{ resource: "docs/MAINTAINER-GITHUB-SETUP.md#4.4" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:36:06Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:37:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

It was `main` until the switch to `AGENTS.md`. New pull requests now aim at `develop`. The price: the home page of the repository shows the README of `develop`. `main` is the release branch.
