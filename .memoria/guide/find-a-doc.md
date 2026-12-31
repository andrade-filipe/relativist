---
type: guide
description: "`docs/README.md` is the single docs entry point; grep it or any doc's frontmatter for a keyword."
sources: [{ resource: "90037db:docs/README.md#L12-L55" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`docs/README.md` is the single catalog, built for retrieval by humans and LLMs. Each doc lists `keywords`; grep the catalog or frontmatter for a term. Frontmatter fields (`title`, `summary`, `keywords`, `modules`, `specs`, `audience`, `status`) let an agent rank relevance without opening the file.

Start here (paths relative to `docs/`):

| Goal | Read |
|---|---|
| Understand the model | `theory/interaction-combinators.md` |
| Understand the system | `architecture/overview.md` |
| Map code to docs | `architecture/modules.md` |
| Install and run | `guides/getting-started.md`, then `guides/README.md` |
| Look up a command | `reference/cli.md` |
| Where the project stands | `current-phase.md` |
| What is next | `reference/next-steps.md` |
| Read the article | `article_read_only/` (PT-BR original + EN translation) |
| Reproduce the paper | `../reproduce_article/README.md` |
| Contribute | `../CONTRIBUTING.md`, `../CODING_STANDARDS.md` |
