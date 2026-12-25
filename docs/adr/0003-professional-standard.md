---
status: proposed
date: 2026-12-24
decision-makers: maintainer (Filipe Andrade)
consulted: none (agent-written record; the maintainer reviews before status becomes accepted)
informed: contributors, via this PR
---

# The professional standard: a thin harness around mature tools

## Context and Problem Statement

Relativist is the pilot for a standard the maintainer wants in the projects he fully owns: building software
with AI agents the way professional teams do. The
[professional-standard design](../superpowers/specs/2026-12-17-padrao-profissional-design.md) (§1) names two
problems. Custom harness work keeps growing while mature tools already cover much of it, and the error rate is
still high: a whole UI was built on a spec assumption that nobody had confirmed.

Two premises from the maintainer bind the answer, both recorded in the
[decision log](../superpowers/specs/2026-12-17-padrao-profissional-grelha.md): there is no one recipe for every
project (what is shared is the protocol, and each project picks its own tools), and there is no harness progress
without benchmarks and evals.

This ADR records the approach. The work, its slices and its order stay in the design (§7 and §8).

## Decision Drivers

- Adopt mature open source; build only what no mature tool covers (design §1, §7.12).
- Every harness change is justified by a measured result, and evals are harness- and model-agnostic (decision
  log, premise 2 and R2).
- A solo maintainer on a ~4-core laptop: no heavy self-hosted platforms (design §2).
- A public open-source project: contributors see the backlog, understand the gates and trust the release.
- No cost surprises: no workflow spends model tokens on a schedule or on untrusted events.

## Considered Options

These are the three approaches of design §5.

1. **A. A thin harness around mature tools.** GitHub for upstream and gates, an AI reviewer, cargo tools for
   quality, an eval runner, OpenTelemetry with Grafana for observability, Starlight for docs; a thin custom layer
   glues them and holds policy. For: each tool is maintained by others and trusted by industry, and the glue is
   small and testable. Against: many tools to wire, pin and keep. **Chosen** by the design: it matches both
   premises and decisions R1 to R4.
2. **B. Build a custom harness** (tracking, gates, evals and dashboards from scratch). For: full control.
   Against: it rebuilds mature products on a solo developer's budget, which is the first risk named above.
   Rejected.
3. **C. Buy an all-in-one hosted platform.** For: a fast start. Against: cost per seat or per run, data outside
   the maintainer's control, and lock-in to one vendor and often one model. Rejected as the approach; a paid
   exception stays possible for one tool at a time.

## Decision Outcome

**Proposed: approach A.** The design's frontmatter says `approved`, but the decision log has no row for the choice
between A, B and C. Accepting this ADR is how the maintainer records it.

What the decision log already records:

| Decision | Recorded answer |
|---|---|
| R1 | the upstream is GitHub Issues and GitHub Projects |
| R2 | evals are harness- and model-agnostic; cost is decided per run |
| R3 | AI review is CodeRabbit on public repos and PR-Agent on private ones |
| R4 | the executable standard (reusable workflows, templates, configs) lives in `andrade-filipe/.github` |
| R6 | the SDD format is retired; the specs become Knowledge Base nodes and history keeps the old text |
| D2 | agents open PRs from a machine account; the maintainer reviews and merges without an admin bypass |

The log also lists calls made by the planner, which the maintainer may override: merge stays human, autonomy grows
per change class only with eval evidence, and Markdown in the repo is the knowledge source (design §4, §9).

Two decisions taken under this standard have their own records: [ADR 0001](0001-kb-graph-adopt-or-build.md)
(the Knowledge Base graph, accepted) and [ADR 0002](0002-release-model.md) (the release model, still proposed).

## Consequences

Good:
- The custom code stays small: policy and glue, not tracking, review, evals or dashboards.
- A harness change can get a verdict (better, worse or inconclusive) instead of an opinion.
- Checks are deterministic first, AI review second, and a person merges until a class of change earns auto-merge
  with evidence (design §9).

Bad / risks:
- Many third-party tools to pin and follow; some are young or proprietary (design §13 and Appendix A).
- The eval tasks are private (design §7.2), so contributors cannot reproduce a harness verdict.
- A verdict may well be *inconclusive*: telling small effects apart takes many tasks (design §7.2).
- A rule against the "wall of tools" must be enforced by hand: a tool that feeds no gate, dashboard or eval is
  not added (design §2).

Costs:
- Eval runs are paid, or use a subscription, and each paid run needs the maintainer's approval (design §11).
- Retiring SDD costs model tokens to distil and verify the specs; the design's figure is an estimate (§11).
- The maintainer's time: reviewing and merging PRs, account and branch-rule setup, and the approvals of §12.

## What is not done yet

As of 2026-12-25 ([current phase](../current-phase.md)):

- **The baseline has not run.** The eval tasks are validated and the campaign files are written, but no agent has
  worked on them yet. No result shows that any harness change is better or worse.
- W3 has its new checks on `develop`. Two changes to what agents read are written and wait for the baseline and their
  eval gate; the third is not written. The SDD specs are still in the tree.
- Maintainer steps are pending, among them installing CodeRabbit, creating the machine account and changing the
  branch rules (issue #62).
- Observability, autonomy, release and rollout (W4 to W7) have not started.

## Open questions

Decisions 11, 13 and 14 of the W3 plan are open and this ADR does not settle them: who merges into `develop`, the
campaign design, and whether the process tasks enter the baseline. They are listed under "What only the maintainer
decides" in the [W3 plan](../superpowers/plans/2026-12-24-w3-first-harness-changes.md).

## More Information

- Design: [professional standard](../superpowers/specs/2026-12-17-padrao-profissional-design.md), §5 (options),
  §7 (the work by pillar), §8 (waves).
- [Decision log](../superpowers/specs/2026-12-17-padrao-profissional-grelha.md).
- Plan of the slice that asked for this record: Task 14 (K6) of the W3 plan named above.
