---
type: decision
description: "Planned supply-chain security: cargo-deny replaces the cargo-audit job, zizmor is required, Actions are pinned by SHA, releases get provenance and SBOM; OpenSSF Scorecard is cut."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L563-L599" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Tool | Use | License | Where, wave | Status |
|---|---|---|---|---|
| cargo-deny | licenses/bans/sources (required) + advisories (scheduled) | MIT/Apache-2.0 | CI, W1 | adopt |
| osv-scanner | second advisory opinion (it caught rustix, anyhow) | Apache-2.0 | scheduled, W1 | adopt |
| Dependabot | grouped dependency PRs | GitHub, free | repo | keep (fix stale PRs) |
| pinact | pin every Action by SHA | MIT | one-off + review, W1 | adopt |
| zizmor | audit workflows | MIT | required, W1 | adopt |
| actions/attest-build-provenance + cargo-cyclonedx | release provenance and SBOM | MIT/Apache-2.0 | release, W6 | adopt |
| Betterleaks | secret scan (gitleaks successor) | MIT | pre-commit + CI, W6 | adopt |
| cargo-fuzz | fuzz the frame parser (reads untrusted bytes) | MIT/Apache-2.0 | scheduled, W6 | adopt |
| OpenSSF Scorecard | badge | Apache-2.0 | — | cut |
