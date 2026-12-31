---
type: guide
description: "Slices E1–E10 define real perf benches (E1, done) and regression checks, replay, mutant and process tasks, campaigns, adapters, statistics, cadence and KB retrieval."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L226-L257" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:19:31Z" }
---
Slices as designed on 2026-12-17; E1 also carries its current state.

- **E1** (agent), **done**: the design asked to replace the then placeholder `benches/benchmarks.rs` with Criterion/divan benches over 3–5 generators from `src/bench/benchmarks/`, small sizes. `relativist-core/benches/benchmarks.rs` now has Criterion benches over four: `dual_tree`, `mixed_net`, `ep_annihilation`, `erasure_propagation`. Done criterion: `cargo bench --bench benchmarks -- --quick` prints real numbers.
- **E2** (approval): CI perf regression by a noise-robust method (instruction counts via gungraun/iai-callgrind, or CodSpeed if free for OSS). Done: an artificial 20% slowdown is flagged.
- **E3** (agent): task format and 5 hand-made **replay** tasks from history; format and grading stay private. Done: reference solution passes, empty one fails, 3 repeats deterministic; **no agent run, no tokens**.
- **E3b** (agent): grow to **≥30 validated tasks** before the first verdict, more replays from small commits (~160 candidates add tests; ~27 are `fix`).
- **E4** (agent): 10 **mutant** tasks (small defect injected in the core to find and fix), validated like E3; selection method is private.
- **E5** (approval): 5 **process** tasks measuring how an agent works, not only correctness; checks are private; validated with scripted trajectories.
- **E6** (agent): `campaign.yaml`: cells = (harness@version, model, cost mode, harness variant), trials, spend cap; paid cells need `approved_by` + date. Done: a dry campaign lists cells and estimated runs.
- **E7** (approval, spends tokens): two adapters first, Claude Code (built in) + control (mini-swe-agent); others only after the first verdict. Done: each runs 1 smoke task on a cheap or local model.
- **E8** (agent): paired per task, bootstrap over tasks, primary metric fixed in advance (private), default verdict **inconclusive**, regressions judged separately. Done: a script prints Δ, 95% CI and verdict for two result folders.
- **E9** (approval): all on the laptop: nightly smoke with local model only (6–8 tasks, k=1); on-demand change gate (≥30 tasks, k=5, A/B interleaved, paid cells approved), required before merging any harness change; weekly drift (control only); monthly rotation. Done: a `campaign.yaml` per cadence in the private repo.
- **E10** (agent): KB retrieval eval level A, no LLM: gold questions → `hit@3`, MRR, in CI. Done: `kb eval` prints hit@3 ≥ baseline.

E9's requirement that a harness change pass the gate was the rule until 2026-12, when it was retired.
