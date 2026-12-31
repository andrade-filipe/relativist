---
type: rule
description: "KB tooling adopts mature OSS first, keeps `build`/`check` deterministic with no LLM, and adds no dependency to the shipped crates."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L9-L43" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Maintainer rule: adopt mature open source before building; build only a thin layer where nothing covers the need.
- `build` and `check` are deterministic (same input, same bytes) and use no LLM, so they can gate CI.
- Run on a 4-core laptop and on GitHub Actions; no Docker, no network, no paid API for the CI path.
- Public repository, English, permissive licenses only (repo is Apache-2.0).
- Typed nodes and edges as in design §7.6.1, with `implements` / `verifies` edges to code and tests.
- Low blast radius: nothing may add a dependency to `relativist-core` or `relativist-cli`.
- Maintenance signal: a release or commit in the last ~6 months; a young single-author project is a risk to price.
