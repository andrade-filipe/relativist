# Architecture decision records

| ADR | Decision | Date |
|---|---|---|
| [0001](0001-kb-graph-adopt-or-build.md) | Adopt or build the Knowledge Base graph, piece by piece | 2026-12-18 |
| [0002](0002-release-model.md) | Release model: release-plz on `main`, tags and changelog only (design; build is W6) | 2026-12-18 |
| [0003](0003-delta-messages-always-compiled.md) | Delta-protocol messages are always compiled | 2026-04-17 |
| [0004](0004-coordinator-caches-partitions.md) | The delta coordinator resolves borders from a cached copy of each partition | 2026-04-17 |
| [0005](0005-archived-frames-try-both-types.md) | An archived frame is told apart by validating it against both payload types | 2026-04-16 |
| [0006](0006-archive-serialize-errors-share-a-variant.md) | `rkyv` send errors reuse `ArchiveValidationFailed` | 2026-04-16 |
| [0007](0007-no-cli-flags-for-round-timeouts.md) | The connect, distribute and collect timeouts have no CLI flags | 2026-04-05 |
| [0008](0008-connect-does-not-check-arity.md) | `Net::connect` does not validate port indices against agent arity | 2026-04-05 |

## Candidates taken from the archive

Decisions looked at while mining `docs/_archive/` (issue #65). Source paths are under `docs/_archive/` at commit
`a909c2a`. The search was partial. A first pass searched most folders for decision
words and read few files. A review then read the decision sections of the `SPEC-19` and `SPEC-18` design verdicts
it checked, the lessons or recommendation sections of `research/` (not the whole files), and a seeded random
sample of 60 of the 664 files in `handoffs`, `briefings`, `plans`, `spec-reviews`, `reviews`, `qa` and `backlog`
(context and note sections of the tasks; decision-word lines of the rest), plus the partial and rejected points of
the round-2 spec defenses. Most of the archive has still not been read.

| Decision | Source | Verdict |
|---|---|---|
| Delta message variants are always compiled, no cargo feature | `spec-reviews/archive/SPEC-19-section-3.4-design-choices-2026-04-17.md` | new ADR 0003 |
| Coordinator resolves borders from cached partitions | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | new ADR 0004 |
| The border graph computes `is_redex` | `spec-reviews/archive/SPEC-19-section-3.2-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/border_graph.rs` |
| Archived frames are told apart by trying both types | `spec-reviews/archive/SPEC-18-section-3.5-design-choices-2026-04-16.md` | new ADR 0005 |
| `rkyv` send errors reuse `ArchiveValidationFailed` | `spec-reviews/archive/SPEC-18-section-3.5-design-choices-2026-04-16.md` | new ADR 0006 |
| `BorderDelta` stays in `merge/`, re-exported by `protocol/` | `spec-reviews/archive/SPEC-19-section-3.4-design-choices-2026-04-17.md` | recorded in `.memoria/rule/core-layers-pure-one-way-dependencies.md` (states the layering reason, not this placement) |
| `has_border_activity` is duplicated; the stats field is canonical | `spec-reviews/archive/SPEC-19-section-3.4-design-choices-2026-04-17.md` | recorded in `relativist-core/src/protocol/types.rs` |
| `DISCONNECTED` is the `FreePort(u32::MAX)` sentinel | `spec-reviews/archive/SPEC-19-section-3.2-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19) |
| `BorderGraph` ships `worker_borders` with the struct | `spec-reviews/archive/SPEC-19-section-3.2-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19) |
| `detect_border_redexes` returns owned values | `spec-reviews/archive/SPEC-19-section-3.2-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19 R12) |
| A missing agent in the cache panics | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/border_resolver.rs` |
| Local reconnections are their own field; `BorderDelta` is unchanged | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19) |
| CON-DUP agent ids are minted by workers in two phases | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19 R48) |
| CON-ERA and DUP-ERA keep the border | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/border_resolver.rs` |
| Resolved borders carry both worker ids | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/border_resolver.rs` |
| Pure-core import guard is a shared test helper that also bans `coordinator` and `worker` | `spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/internal/pure_core_guard.rs` |
| `InitialPartition` is not acknowledged | `spec-reviews/archive/SPEC-19-section-3.3-2.26C-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/types.rs` |
| The delta loop talks to I/O through a synchronous `WorkerDispatch` trait | `spec-reviews/archive/SPEC-19-section-3.3-2.26C-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/types.rs` |
| `delta_mode` and `strict_bsp` are independent | `spec-reviews/archive/SPEC-19-section-3.3-2.26C-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19 R40) |
| Previous border state is seeded at round 0 | `spec-reviews/archive/SPEC-19-section-3.3-2.26C-design-choices-2026-04-17.md` | recorded in `relativist-core/src/worker.rs` |
| Delta convergence needs three conditions | `spec-reviews/archive/SPEC-19-section-3.3-2.26C-design-choices-2026-04-17.md` | recorded in `relativist-core/src/merge/grid.rs` (the check before resolution; a looser one runs after it) |
| `delta_mode` defaults to off and changes no existing behaviour | `spec-reviews/archive/SPEC-19-section-3.5-3.6-2.26D-design-choices-2026-04-17.md` | belongs to #63 (SPEC-19 R41, R42) |
| Flag mask unchanged; error variants are tuples | `spec-reviews/archive/SPEC-18-section-3.5-design-choices-2026-04-16.md` | belongs to #63 (SPEC-18) |
| Worker does not reduce its partition by streaming | `design-docs/2026-05-05-stress-test-large-nets-design.md` | recorded in `.memoria/fact/streaming-reduction-is-not-shipped.md` (decision only, no reason) |
| One process per benchmark repetition, for peak memory | `design-docs/2026-05-05-stress-test-large-nets-design.md` | recorded in `.memoria/fact/stress-curve-in-process-rss-contamination.md` |
| Stress-curve stop rule: wall time, memory share, OOM | `design-docs/2026-05-05-stress-test-large-nets-design.md` | recorded in `.memoria/fact/stress-curve-stop-reasons-and-resume.md` (decision only, no reason) |
| High variation is flagged, not filtered out | `design-docs/2026-05-05-stress-test-large-nets-design.md` | recorded in `docs/benchmarks/campaigns/stress-curve.md` (decision only, no reason) |
| Merge campaign branches straight into `main` | `design-docs/2026-05-05-stress-test-large-nets-design.md` | not in force: replaced by the GitFlow-lite model |
| Codecs compose through `wire_add_into` and `wire_mul_into` | `design-docs/2026-05-06-horner-distributed-evaluation-design.md` | belongs to #63 (SPEC-27 R13a') |
| Results are `BigUint`; the Church caps stay | `design-docs/2026-05-06-horner-distributed-evaluation-design.md` | belongs to #63 (SPEC-27) |
| Legacy positional `compute` stays next to `--codec` | `design-docs/2026-05-06-horner-distributed-evaluation-design.md` | belongs to #63 (SPEC-27 R21) |
| Lambda calculus codec is deferred | `handoffs/2026-05-06-spec27-horner-revision-handoff.md` | belongs to #63 (SPEC-27 section 5) |
| A codec may skip the one-redex check for inputs already in normal form | `qa/D-015-spec27-horner-qa.md` | recorded in `relativist-core/src/encoding/traits.rs` |
| Dense or sparse is chosen by `max_live_id + 1` | `plans/archive/2026-05-04-d011-partition-perf-fix.md` | recorded in `.memoria/decision/arena-size-is-max-live-id.md` |
| No id recycling under delta or streaming | `spec-reviews/archive/SPEC-REVIEW-22-round-1-2026-04-24.md` | recorded in `.memoria/decision/recycling-off-under-delta-and-streaming.md` |
| Per-round network and compute time take the maximum over workers | `handoffs/archive/2026-05-05-D012-instrumentation-restore-handoff.md` | recorded in `.memoria/fact/network-and-compute-time-zero-bug.md` |
| Debug counters are always fields; only writes are debug-only | `backlog/archive/TASK-0598-debug-assertions-abi-drift.md` | recorded in `relativist-core/src/net/core.rs` |
| Bench streaming path assembles through `SparseNet`, not `merge` | `reviews/archive/REVIEW-PHASE-D011-tier3-hardening-bench-2026-04-30.md` | recorded in `relativist-core/src/bench/suite.rs` |
| Legacy `Pull*` coordinator states are kept as a projection | `reviews/archive/REVIEW-PHASE-D011-tier3-hardening-bench-2026-04-30.md` | recorded in `relativist-core/src/coordinator.rs` |
| Unsupported sparse benchmarks fail instead of falling back | `reviews/archive/REVIEW-PHASE-D011-tier3-hardening-bench-2026-04-30.md` | recorded in `relativist-core/src/bench/suite.rs` |
| Departed workers are detected, their work is not reclaimed | `next-steps.md` | recorded in `relativist-core/src/protocol/coordinator.rs` |
| Coordinator also works as a worker | `plans/archive/2026-04-24-tier-4-master-plan.md` | belongs to #63 (SPEC-20) |
| Tier-by-tier bundle order | `plans/archive/2026-04-24-tier-4-master-plan.md` | not in force: a schedule of the retired process |
| Six-stage SDD pipeline and its agents | `WORKFLOWS.md` | not in force: SDD was retired |
| TCP campaign keeps the v1 22-column CSV | `plans/archive/2026-05-02-bench-docker-v2-tcp-rodada-design.md` | not in force: design of one finished campaign |
| Single crate with feature-gated modules | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | not in force: the workspace has two shipped crates |
| Typed errors with `thiserror`, no `anyhow` | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | recorded in `.memoria/rule/rust-code-standards.md` (decision only, no reason) |
| TLS, metrics off by default | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | belongs to #63 (SPEC-10, SPEC-11) |
| Security tiers: none, token, token and TLS | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | belongs to #63 (SPEC-10) |
| Bulk synchronous parallel model | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | belongs to #63 (SPEC-13) |
| Deterministic simulation testing is not in v1 | `research/pesquisa/07-synthesis/PESQ-023-decision-matrix.md` | belongs to #63 (SPEC-13) |
| `bincode` 1.x | `backlog/archive/TASK-0096.md` | not in force: the code uses `bincode` 2 |
| Agent and worker ids are type aliases | `backlog/archive/TASK-0003.md` | belongs to #63 (SPEC-02) |
| Partitions are sent to workers concurrently | `backlog/archive/TASK-0089.md` | belongs to #63 (SPEC-06 R21) |
| Shutdown bytes are left out of per-round metrics | `spec-reviews/archive/SPEC-06-round2-defender.md` | belongs to #63 (SPEC-06) |
| A `link` wrapper guards removed agents; `Net::connect` is unchanged | `spec-reviews/archive/SPEC-03-round2-defender.md` | belongs to #63 (SPEC-03) |
| Timeouts are compile-time defaults | `spec-reviews/archive/SPEC-07-round2-defender.md` | new ADR 0007 |
| `Net::connect` does not check port arity | `spec-reviews/archive/SPEC-02-round2-defender.md` | new ADR 0008 |
| Departures are processed before joins in the same round | `backlog/archive/TASK-0447-combined-join-and-departure-same-round.md` | belongs to #63 (SPEC-20) |
| Solo mode reduces in batches to stay open to joins | `backlog/archive/TASK-0425-solo-reducing-state-batch-loop.md` | belongs to #63 (SPEC-20 R33a) |
| A serializing in-memory transport keeps tests honest | `backlog/archive/TASK-0212.md` | belongs to #63 (SPEC-13 R52) |
| `chunk_size == u32::MAX` takes the non-streaming path | `backlog/archive/TASK-0567-r26-short-circuit-and-isomorphism-oracle.md` | belongs to #63 (SPEC-21 R26) |
| No work stealing under bulk synchronous rounds | `research/pesquisa/03-design-patterns/PESQ-011-work-stealing.md` | belongs to #63 (SPEC-13) |
| `bincode` rather than `postcard` | `research/pesquisa/02-rust-frameworks/PESQ-007-paladin.md` | belongs to #63 (SPEC-18 section 5.1) |
