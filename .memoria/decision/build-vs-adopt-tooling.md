---
type: decision
description: "Adopt mature tools, integrate policy and formats, build only thin glue, and drop anything without a measured benefit."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L412-L455" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The risk is real but sits at the periphery, where mature tools exist.

- **Adopt:** evals (Harbor/Inspect), agent cost and tokens (Claude Code OTel), dashboards (Grafana), boards and status (GitHub Projects), sandbox (native, then a dedicated tool).
- **Integrate:** policy as code (Rego/Cedar + Conftest), slice templates (spec-kit preset or OpenSpec), OTel export, the decision queue on GitHub.
- **Build:** only the thin glue no mature tool covers.
- **Drop:** anything without a measured benefit. As of 2026-12-17 no eval result existed for the current harness; E3–E9 produce the first.
