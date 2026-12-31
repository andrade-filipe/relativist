---
type: idea
description: "A public repository grants no use rights; a missing or empty root `LICENSE`/`COPYING` is a hard blocker that stops the license audit."
serve_quando: ["I am about to make a repository public and do not know whether others may legally use it."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L27-L65,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:17Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Criterion 1 passes only if a top-level `LICENSE` or `COPYING` exists and is non-empty. Publishing on GitHub or any platform gives downstream users no rights; only an explicit license file does (REF-0202; REF-0201 Ch. 9).

On failure, mark the other criteria blocked and stop at this remediation: add a verbatim OSI-approved license, with human approval first. Never draft custom terms.

Anti-patterns: `hidden-or-missing-license`, `public-repo-as-implied-open-source`.
