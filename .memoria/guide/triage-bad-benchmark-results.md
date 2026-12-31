---
type: guide
description: "On `correct=false` stop (G1 regression); on slow runs check power plan, heat and load; CV > 0.15 across many configs means rerun Phase 1 clean."
sources: [{ resource: "90037db:docs/reference/troubleshooting.md#L111-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**`correct=false` in a CSV:** stop immediately, it is a G1 regression.
1. Run `cargo test`; all must pass (the source says 690+).
2. Inspect `raw/phase1/<bench>.log` or `raw/phase2/metrics_*.json` for the config.
3. File an issue with the datapoint and log.

**Wall clock too high:** check that the power plan did not revert to Balanced (`powercfg /getactivescheme`), thermal throttling (cool ~30 min) and background load (browser, IDE, AV scan).

**CV > 0.15 across many configs:** the machine had background load; rerun Phase 1 clean. Marking single runs `keep` does not fix a systemic pattern.

Hygiene and CV triage: `docs/benchmarks/campaigns/v1-local-baseline.md` §1.4 and §4.2.
