---
type: decision
description: "The engineering harness is a small, testable glue and policy layer over mature tools; a custom build and an all-in-one platform were rejected."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L93-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Chosen (A):** GitHub for upstream and gates; CodeRabbit/PR-Agent for review; cargo-* for quality; Harbor for evals; OTel + Grafana LGTM for observability; Starlight for docs. A thin custom layer only glues and holds policy. Cost: many tools, but each is maintained by others and trusted by industry, and the glue is small and testable. It matches both premises of the design and decisions R1–R4.

**Rejected:**
- **B, custom harness** (tracking, gates, evals, dashboards from scratch): full control, but rebuilds mature products on a solo-dev budget, exactly the risk in §1 of the design.
- **C, all-in-one hosted "AI SDLC" platform** (Linear + paid review + hosted evals/observability): fast start, but cost per seat/run, data outside the maintainer's control, and lock-in to one vendor and often one model. Paid exceptions are allowed per tool, e.g. CodeRabbit free on public repos.
