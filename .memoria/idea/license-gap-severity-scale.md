---
type: idea
description: "No LICENSE, bespoke terms or a root GPL-incompatible dependency are CRITICAL; SPDX coverage below 80% or a missing Apache NOTICE are MEDIUM."
serve_quando: ["A license audit flagged missing headers, NOTICE or provenance and I must judge how serious each is."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/license-readiness-reviewer.md#L89-L111" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- CRITICAL: public repo with no LICENSE (no downstream use rights); bespoke license; GPL-incompatible dependency at the root of the dependency tree.
- HIGH: LICENSE present but non-OSI or non-DFSG; no provenance model declared; no SPDX headers at all.
- MEDIUM: SPDX coverage below 80%; NOTICE missing for Apache 2.0; CLA without documented reason.
- LOW: coverage 80–95%; minor formatting deviation from the standard text.
- INFO: license appropriate and fully applied; note the provenance model.
