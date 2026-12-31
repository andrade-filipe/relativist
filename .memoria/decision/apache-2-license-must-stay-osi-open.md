---
type: decision
description: "Apache-2.0 replaced MIT to protect author and contributors through a patent grant, and had to remain OSI-open because the published article promises open source."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-06-25-open-source-launch-readiness-design.md#L83-L128,L129-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
---
Author's decision, 2026-06-25.

- The concern with MIT was that the author worried about being "robbed".
- Apache-2.0 is permissive and adds an explicit patent grant and termination clause.
- Constraint: the TCC article (graded 10) publicly promises that Relativist is open source, so the license had to stay OSI-open for that claim to hold.

The same design planned a lightweight SPDX header policy in `CODING_STANDARDS.md`, with mass insertion across source files deferred. When checked on 2026-12-31, `CODING_STANDARDS.md` had no SPDX policy and no `.rs` file had an `SPDX-License-Identifier`.
