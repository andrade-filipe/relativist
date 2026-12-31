---
type: decision
description: "Gates are required, informative or scheduled; a new gate starts informative and is promoted only by explicit decision after a few green weeks (P9)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L412-L455" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:19Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Required** blocks merge; **informative** comments on the PR and never blocks; **scheduled** runs on a timer and opens an issue.

Planned assignment (2026-12-17):
- Required: fmt, clippy `-D warnings`, lib tests, doctests, deny licenses/bans/sources, semgrep (after triage), branch-policy (existing).
- Informative: CodeRabbit, coverage delta (later a required ratchet), mutation on the diff (core only), kb check (report mode), machete.
- Scheduled: deny advisories and osv-scanner (daily in this plan; the deny advisories scan in place runs weekly, Mondays 07:00 UTC, in `.github/workflows/deny-advisories.yml`), full core mutation (weekly), extended tests (nightly).
