---
type: fact
description: "Unverified in the design: issue types on personal accounts, classic PAT for Projects, pre-1.0 Harbor, CodSpeed and mutants costs, possible false positives, LGTM RAM."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L523-L562" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Issue types and fields for personal accounts were announced GA on 2026-11-11, but the public roadmap item lost its GA label on 2026-12-04: confirm in Settings → Planning (fallback: Project fields).
- User-level Projects seem reachable only with a classic PAT; test in a sandbox before automating.
- Harbor is pre-1.0: pin and re-validate on every upgrade.
- CodSpeed free tier for OSS and the exact `cargo-mutants --in-diff` cost on CI were not measured.
- The `relativist-cli` wildcard dependency and the `cargo machete` findings may be false positives.
- Real RAM/CPU of otel-lgtm on the maintainer's laptop: to be measured in O2.

Left to the builder: exact action versions and SHAs at implementation time, the exact semgrep rule set, dashboard layout, and task selection for E3/E4 (prefer small commits, < 200 lines).
