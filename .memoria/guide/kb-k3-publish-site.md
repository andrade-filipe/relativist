---
type: guide
description: "K3 needs the maintainer to enable GitHub Pages via Actions and a least-privilege deploy job that runs on push only; done when `/llms.txt` and a node page return 200."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L308-L352" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Class A in the plan: public output only. At plan time (2026-12-24, updated 12-25) GitHub Pages was off and the default branch was `main`.

1. Maintainer: Settings → Pages → source "GitHub Actions"; allow the chosen branch in the `github-pages` environment.
2. Agent: a deploy job with only `pages: write` and `id-token: write`, on push to that branch, never on a PR.

Done when `curl -so /dev/null -w '%{http_code}' https://andrade-filipe.github.io/relativist/llms.txt` prints `200`, and the same for a node page.
