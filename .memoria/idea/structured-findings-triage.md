---
type: idea
description: "Merge duplicate findings with a corroboration count, rank by severity then corroboration, name every reviewer, keep lone findings, and emit schema-bound YAML."
serve_quando: ["Several reviewers audited the same thing and I must merge overlapping findings into one ranked list."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-aggregator.md#L28-L70,L71-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The aggregator only triages: it reads the four reviewer YAML files and the triage schema, never the repository, and writes only the report.

1. Merge findings about the same gap (a missing LICENSE seen by docs and license reviewers) into one with `corroboration_count` ≥ 2 and all `cited_reviewers`.
2. Sort CRITICAL → HIGH → MEDIUM → LOW → INFO, then by `corroboration_count` descending.
3. Record clusters spanning dimensions in `cross_dimension_notes` (e.g. secrets in git history may require a rewrite that touches license-relevant commits and block the license recommendation).
4. Give each CRITICAL and HIGH finding an integer `remediation_order`, where 1 must happen first ([go-public-remediation-order](../idea/go-public-remediation-order.md)).
5. Write `review-state/round-<N>/triage-report.yaml` per `glue/triage-schema.yaml`.

Anti-patterns: attributing to "the reviewers" instead of a named one; free-form narrative instead of YAML; suppressing a single-reviewer finding (low corroboration is metadata, not a reason to drop).

Report shape: `aggregation_run` (`round`, `reviewers_consumed`, `timestamp` ISO 8601); `severity_distribution` (`critical`, `high`, `medium`, `low`, `info`); `cross_dimension_notes`; `aggregated_findings` with `id` (`agg-001`), `severity`, `corroboration_count`, `cited_reviewers` (or `cited_reviewer`), `surfaces`, `check` (e.g. `public-repo-licensed-corrective`), `detail`, `remediation`, `remediation_order`, `source_refs` (e.g. "REF-0202 public-repo-licensed-corrective", "REF-0201 apply-license-canonically").

Tools: `read_file`, `write_file` only, no web. Constants: `context-curation-discipline`, `bounded-tool-surface`, `minimal-sufficient-context`, `observable-agent-traces` (the report is the trace), `deterministic-outer-loop` (fixed 5 steps, ends when the file is written).
