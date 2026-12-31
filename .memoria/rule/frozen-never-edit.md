---
type: rule
description: "Partly out of date, open the note: Never edit the v1-feature-complete branch, v* tags, reproduce_article/results/, docs/article_read_only/ (published article evidence) or docs/_archive/ (history)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L106-L135" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
---
**Since the switch to `AGENTS.md`:** AGENTS.md is active and CLAUDE.md only imports it; it freezes all of reproduce_article/, and a new reproduction writes to reproduce_article/results/reproduction/ (AGENTS.md, "Never").

Frozen: never edit.

- The branch `v1-feature-complete` and the `v*` tags.
- `reproduce_article/results/` and `docs/article_read_only/`: evidence of a published article.
- `docs/_archive/`: history.

The draft narrows the benchmark freeze to `results/` so the scripts can be repaired; this draft is not active, and `CLAUDE.md` is in force. Source of the narrowing and its reason: the table "What each part of today's CLAUDE.md becomes" in `docs/superpowers/specs/2026-12-24-agents-md-draft.md` (unit #5), row "Benchmarks frozen (17, 110)".
