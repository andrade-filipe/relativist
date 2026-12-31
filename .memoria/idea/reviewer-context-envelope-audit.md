---
type: idea
description: "Give each parallel reviewer only its prompt, repo path, output path and round; near-identical severity spreads or zero corroboration signal leaked context."
serve_quando: ["my parallel review agents return suspiciously similar findings, or later ones seem to repeat what earlier ones found"]
sources: [{ resource: "90037db:.claude/open-source-readiness/glue/reviewer-dispatch-template.md#L1-L59" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:07:02Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Envelope (nothing more): system = `You are [reviewer_name] for the Open-Source Readiness Pack. Your dimension: [dimension_label]` plus that reviewer's full agent file; user = repository path, `OUTPUT_PATH` (`review-state/round-<N>/reviewer-outputs/<dimension>.yaml`) and round.

Excluded:
- Peer findings or output paths (check that no other output path appears in the dispatch prompt).
- The aggregator schema `glue/triage-schema.yaml`: reviewers write their own per-dimension YAML and the aggregator converts it.
- Prior-round output: from round 2 on, inspect the repository afresh.
- What others look for, who runs in parallel, or the pack structure.
- Preloaded repository files: the reviewer reads them with its own tools.

Dispatch all four at once. Sequential dispatch lets the orchestrator see early results and leak them into later prompts; parallel also takes one wall-clock round instead of four.

Contamination symptoms (`shared-context-between-reviewers`, the main failure mode, from `adversarial-review-pipeline-pack.md`):
- All four have similar severity distributions.
- Later reviewers mention what only earlier ones could have found.
- No finding has `corroboration_count > 1`, read by the source as convergence on one framing instead of independent discovery of the same gap.

Fix: check that each `context_sent` in `review-state/round-<N>/orchestrator-trace.jsonl` holds only the allowed elements.
