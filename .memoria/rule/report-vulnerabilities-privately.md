---
type: rule
description: "Never open a public issue for a vulnerability; use GitHub private reporting (preferred) or email with subject \"[SECURITY] relativist\"; fixes go to the latest development line only."
sources: [{ resource: "90037db:SECURITY.md#L1-L63" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Channels:**
1. Preferred: GitHub **Security → Report a vulnerability** (Security Advisories), private until fixed.
2. Email the address in `SECURITY.md`, subject `[SECURITY] relativist`.

**Include:** description and impact; steps to reproduce (a minimal `.bin`/`.ic` net or command sequence is ideal); affected version/commit; suggested remediation.

**Expect** (solo-maintained, best effort): acknowledgement within ~7 days; assessment and fix plan after triage; coordinated disclosure with an agreed timeline, and credit in the advisory/changelog unless you prefer anonymity.

**Supported versions** (no LTS branch):

| Version / branch | Supported |
|---|---|
| `develop` (HEAD), active development | yes |
| `main` (integration) | yes |
| `v1-feature-complete` | no, frozen archive |

The frozen `v1` tag (`v0.10.0-bench`) is an archival research snapshot and gets no fixes.
