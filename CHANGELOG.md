# Changelog

All notable changes to Relativist are recorded here. The narrative is
**condensed per release** — for the full bundle-level history, see the
frozen `docs/_archive/progress.md`. For future work, see
`docs/reference/next-steps.md`.

The format is loosely inspired by [Keep a Changelog][1]. Historical
entries below refer to the `D-NNN` bundles of the original Spec-Driven
Development process (now retired; how work flows today is in
`CONTRIBUTING.md`). Versioning follows
[Semantic Versioning][2] from v0.20.0-pre onward; earlier v0.x
releases predate the formal version policy.

> **Version note.** The Cargo version of the tags `v0.20.0`, `v0.21.0`
> and `v0.22.0` still reads `0.20.0-pre` (the manifest was not bumped
> for those releases); `Cargo.toml` reads `0.23.0` from `v0.23.0` on.
> Section headings below follow the git tag names. File paths in older
> sections are as at the release; since v0.23.0 the locked results and
> scripts live under `reproduce_article/` and review/QA notes under
> `docs/_archive/`.

[1]: https://keepachangelog.com/en/1.1.0/
[2]: https://semver.org/spec/v2.0.0.html

## [Unreleased]

Future work tracked in `docs/reference/next-steps.md`.

### Security

- **Default Unix socket:** with `--transport unix` and no `--socket-path`, the
  socket is now `~/.relativist/run/relativist.sock`, in a folder that only you
  can enter. It was `/tmp/relativist.sock`, a name that another user of the
  machine could take first. **If something of yours expects the old path**, or
  the coordinator and the worker run with different home folders (two users, two
  containers), pass the same `--socket-path` to both.
- **Docker Compose:** the coordinator's port 9000 is now published on
  `127.0.0.1` only. The Compose file sets no token, and before, a machine that
  could reach yours could join as a worker. **If you join workers from another
  machine through Compose**, set a token and change the published address
  (`docs/operations/docker.md`).

### Fixed

- **Partitioning:** removing an agent also erased the link between two borders
  when one of them had the number of the agent, and the merge lost the wire:
  agents stayed behind and interactions were missing, with no error (since
  0.20.0-pre).
- **Partitioning:** in runs in one process with three workers or more, a new
  border could take the id of a free port already linked to another, and the
  merge connected the wrong agents. It needed a second round (strict mode), or
  a net that starts with two linked free ports (since 0.20.0-pre).
- **Merge:** a wire that crossed three borders or more, because the workers
  had joined them two by two, could be connected to the wrong port. Whether it
  happened depended on the order of the borders in the map. Up to 0.11.0, two
  borders were enough. Such a wire also counts as one border redex now, not as
  one for each border (SPEC-05 R5a).
- **Reduction:** a rule lost the wire between two auxiliary ports of the
  active pair, unless the wire closed on itself, so ports stayed without a wire
  and the result could be wrong, also in a sequential run. SPEC-03 R25 asked
  for this and is corrected (since the first version).
- **Reduction:** a CON that met a DUP with its auxiliary ports joined left two
  DUP closed on themselves, and not the two crossed DUP of the rule (since
  0.20.0-pre).
- **Reduction:** agents with their auxiliary ports joined now follow the rules
  with no shortcut. The result is the same, but nets that have them, such as
  the ones with Church(0), count more interactions than before, and the count
  no longer depends on the order.

---

## [v0.23.1] — 2027-01-01 — safer update and install, fixes, metrics over HTTP

Security fixes and fixes found since v0.23.0, `/metrics` for the coordinator,
and one command that judges every change. The wire protocol version is the same
as in v0.23.0.

### Security

- **`relativist update`:** it downloaded into a fixed folder inside the system's
  temp folder, so on a machine with a shared temp folder what was verified was
  not guaranteed to be what got installed. The download now goes to a new
  private folder next to the install folder (#146).
  **Who is affected:** whoever runs `relativist update` on a Linux machine shared
  with other users. The installed v0.23.0 or older keeps the old updater, so on
  such a machine **move to this version with `scripts/install.sh`, not with
  `relativist update`**:

  ```bash
  curl -sSfL https://raw.githubusercontent.com/andrade-filipe/relativist/main/scripts/install.sh | sh
  ```

  The script installs to another folder, and `relativist update` had put
  `~/.relativist/bin` in front of the `PATH`: remove the old copy with
  `rm -f ~/.relativist/bin/relativist`, open a new terminal and check
  `relativist --version`.
- **Checksums:** `relativist update` and `scripts/install.sh` install nothing
  unless `SHA256SUMS` downloads and lists the file, under its exact name, with
  the same hash. Before, they went on without the list (#111).
- **Token file:** the file that `--token auto` writes is private from its first
  byte, and a link at that path is replaced, not followed (#114). A device, a
  socket, a pipe or a folder there is now an error and is left as it is, and
  writing the token no longer removes a file it did not create (#118).
- **TLS flags:** `--tls-cert`, `--tls-key` and `--tls-ca` (builds with
  `--features tls`) now stop the program with an error, because no transport
  encrypts yet. Use a private network, a VPN or an SSH tunnel (#112).
- **Dependencies:** `Cargo.lock` refreshed to clear 12 advisories, 1 unsound and
  2 yanked crates; `deny.toml` carries a time-boxed ignore for the unmaintained
  `bincode` 2 (#42, #37).

### Added

- **Observability:** in a build with `--features metrics`, `coordinator
  --metrics-port <PORT>` serves `/health`, `/ready` and `/metrics` during the
  run (#136). `/metrics` carries the numbers of the run, updated after the
  workers register, at the end of each round and at the end (#149).
- **CI and tooling:** semgrep rules check that the core does no I/O and that
  `reduction/` and `protocol/` do not import the layers above them (#91), that
  `unsafe` has a `SAFETY` comment, that nothing uses `anyhow`, and that the
  library prints only in the files that write command output and reports (#99);
  an error in the knowledge-base graph fails the check (#92); the knowledge base
  is built as a site, nothing is published (#100); coverage and mutation testing
  inform, without blocking (#71, #74); the tests of the `tls` feature run on
  every pull request (#84).
- **Tooling:** `cargo xtask kb build`, `check` and `catalog` for the knowledge
  base (#73, #101).
- **Tests and benches:** the counters of `reduce_n` per category are pinned on a
  mixed net (#76); Criterion benches over four net generators (#69).

### Fixed

- **CLI:** `compute --codec` / `--encoder` with `--workers N` now reduces on the
  in-process grid and honours `--metrics`; it used to ignore both and reduce
  with `reduce_all` (#134).
- **Observability:** the default log filter now targets `relativist_core`
  (the crate split had left it matching nothing), and coordinator, worker and
  partition lifecycle INFO events are shown by default again (#36).
- **Protocol:** TCP connects are bounded by a 10 s timeout instead of
  waiting on the OS default (#39).
- **Protocol:** while the coordinator waits for its workers, a connection that
  sends no valid `Register` is dropped and the wait goes on; before, it ended the
  run (#113).
- **CLI:** the net that `coordinator -o` and `local -o` write keeps all its
  free ports. One of them could be lost, because the search for the number to
  print disconnected it before the net was saved. These files no longer have a
  root set, unless the input already had one; `relativist decode` finds it by
  itself, other readers call `discover_root` (#89).
- **CLI:** `worker` reads the token from `RELATIVIST_TOKEN` when `--token` is
  absent, as the documentation and SPEC-10 R13 already said (#88).
- **Strict mode over TCP:** `coordinator --strict-bsp` now reduces each border
  redex once per round, as `local --strict-bsp` already did. Before, a redex
  that the partitions cut in every round was never reduced, and the run did
  not end (#95).
- **Docker:** the image build could ship an empty program that answers nothing;
  the sources are now compiled again and the build fails otherwise (#106).
- **Benchmarks:** `MemoryProbe::peak_bytes` is never below a value that
  `current_bytes` returned before in the same process (#87).
- **CI:** the Extended Tests workflow is green again (#46).

### Removed

- **Cargo features:** `otel`, which had no code behind it: it only changed the
  `otel_enabled` field of the first log line, which is gone too. It comes back
  with the OpenTelemetry export (SPEC-11 §3.4). Four dependencies that nothing
  used left with it: `opentelemetry`, `opentelemetry_sdk`, `tokio-rustls` and
  `rayon`. `tls` stays (#122).

### Changed

- **Contributing:** one command, `./check.sh`, judges a change on a developer
  machine and in CI, in the place of `ci.yml` and the pre-push hook. Three
  checks (`line / check`, `line / guard`, `line / review`) decide what enters
  `develop`, which becomes the default branch. `AGENTS.md` replaces the long
  `CLAUDE.md`, the agent files and the skills (#110).
- **CI:** full `cargo-deny` policy, and GitHub Actions pinned by SHA with
  least-privilege permissions (#48).
- **GitHub:** the repository uses shared issue forms (#49) and a shared
  issue-intake gate (#50).
- **API:** `TransportConfig` has a new public field, `connect_timeout`; code
  that lists every field of the struct has to add it (#39).
- **Dependencies:** `lz4_flex` 0.11 → 0.14, `base64` 0.22 → 0.23, `num-bigint`
  0.4 → 0.5 and a group of patch and minor updates (#97, #98, #121, #123);
  `rustls-pemfile` is gone, PEM files are read with `rustls-pki-types` (#84).
  The errors for a bad certificate or key file have new texts, which never quote
  the file.
- **SPEC-09:** the memory gate that asked the sparse form to take less than 80%
  of the dense one on `dual_tree` is withdrawn, because it can not hold there
  (#86). The tests now measure the nets themselves.

### Documentation

- The `coordinator` and `worker` commands in the documentation parse, and the
  Docker example works (#104, #108, #131).
- ADR 0001: adopt or build the knowledge-base graph (#40).
- ADR 0002: release model with release-plz, design only (#51).
- Plan of the third wave, the first changes to the agent harness (#81).
- Knowledge base: pilot migration of the net and reduction specs (#45); the
  SDD corpus is marked as retired and being migrated (#68).
- Changelog backfilled for v0.11.0 and v0.20.0–v0.23.0 (#70).

---

## [v0.23.0] — 2026-06-26 — open-source launch readiness and dependency convergence

Brings `develop` and `main` back to one lockfile, clears every open
Dependabot alert, and lands the open-source launch work (licence,
governance, RPI workflow, docs reorganisation, GitFlow-lite branching).

### Security

- Security audit gate green: `rustls-webpki` 0.103.10 → 0.103.13
  (RUSTSEC-2026-0098/0099/0104), `rkyv` 0.8.15 → 0.8.16
  (RUSTSEC-2026-0122).
- `rand` 0.8 → 0.9.3, clearing RUSTSEC-2026-0097. `AuthToken::generate`
  migrated to the fallible `TryRngCore::try_fill_bytes`; an OS-entropy
  failure panics rather than minting a weak token (#25, #27).
- `opentelemetry` / `opentelemetry_sdk` unified at 0.32. All 8 open
  Dependabot alerts resolved.

### Changed

- Cargo workspace version bumped to 0.23.0.
- **GitFlow-lite branching:** `v2-development` renamed to `develop`; a
  `branch-policy` PR gate enforces branch names, PR targets and
  Conventional Commit titles (#1); `CODEOWNERS` and an RPI-style PR
  template added; the maintainer guide was synced with the applied branch
  protection (#24).
- **CI:** green gate with two-tier tests (#1); Dependabot config (cargo and
  Actions, weekly) and a non-blocking `cargo audit` job (#7); routine
  dependency bumps (`clap`, `clap_complete`, `serde_json`, `opentelemetry`,
  and the `checkout`, `upload-artifact`, `download-artifact`,
  `login-action` and `action-gh-release` actions).
- **Docs:** `README` logo header, tagline and badges (#19); harness refresh
  and an article README (#21); TDD (test-first) enforced across
  contributing, coding standards and RPI agents (#3).

### Open-source launch readiness (2026-06)

- **Relicensed from MIT to Apache-2.0** (`LICENSE`, `NOTICE`). The author is the
  sole copyright holder, so the relicense is clean. Apache-2.0 adds an explicit
  patent grant and termination clause while remaining OSI-permissive.
- **Workflow change:** retired the Spec-Driven Development pipeline in favour of
  **RPI** (Research → Plan → Implement). New `.claude/agents/` (researcher,
  planner, implementer), new `CODING_STANDARDS.md`, rewritten `CONTRIBUTING.md`.
  The 12 SDD agents and all per-bundle SDD artifacts are frozen, read-only, under
  `docs/_archive/`.
- **Reproducibility consolidated:** frozen benchmark evidence and the scripts that
  produced it moved to a reserved `reproduce_article/` folder with its own README,
  claim→evidence map, and reproducibility table.
- **Governance added:** `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1),
  `GOVERNANCE.md`, `SECURITY.md`; `docs/MAINTAINER-GITHUB-SETUP.md` for the
  GitHub-side configuration.
- **Documentation reorganised:** `specs/` → `docs/specs/`, 11 Portuguese guides
  consolidated into 6 English guides, new English architecture, theory,
  reference and operations docs, an LLM-friendly doc catalog with frontmatter
  (plus a `doc-curator` skill and `doc-catalog` agent); research notes and
  unshipped designs moved to `docs/_archive/`; `docs/INDEX.md` rewritten for
  the lean layout.
- **Hygiene:** hardened `.gitignore`/`.gitattributes` (LF-pinned scripts) and
  removed build/log junk. The reorganisation commits changed no library
  behaviour; the only behavioural code change in this release is the `rand` 0.9
  migration in `AuthToken::generate`. The rest is a handful of test fixes (test
  paths after the moves, CI-environment memory-probe assertions), a
  behaviour-preserving clippy refactor, the `rust-toolchain.toml` pin and the
  dependency bumps.

---

## [v0.22.0] — 2026-05-18 — multi-container Horner distribution (D-017)

### Added

- `compute --encode-only`: stop after encoding and write the pre-reduction
  net, so an encoded net can be handed to a separate coordinator.
- `decode` subcommand: reads a reduced net back into a value, with
  `discover_root` recovery (mirrors `compute`).
- `scripts/horner_distributed_demo.sh`: encode, run a coordinator plus N
  worker containers over TCP with `docker compose`, merge, decode and
  cross-check the result against the in-process run. `docker-compose.yml`
  coordinator paths are parameterised by environment variables, with
  backwards-compatible defaults.
- Consolidated operator runbook `docs/demos/horner_runbook.md` (cheat-sheet,
  pre-flight, five invocation patterns, log inspection, troubleshooting) and
  a multi-container variation in `docs/demos/live_demo.md`.
- Encode/decode round-trip integration tests (compute `--encode-only`,
  `decode`, round trip and the reduced-net output).

### Fixed

- `compute --output` now also writes the reduced net, symmetric with
  `--encode-only`.
- Demo script exit-code and Windows path-conversion guards; a test working
  directory and an acceptance-rate guard in the round-trip tests.

### Known limitations

- Remaining quality-of-life items for the demo scripts and a TCP-localhost
  smoke test are deferred to the next bundle.

---

## [v0.21.0] — 2026-05-16 — HornerCodec decoder extension (D-016)

### Added

- **Decoder envelope:** the Horner decoder (`biguint_readback`) now reads
  single-iteration polynomials with any cofactor `c1` in `[0, 1025]` and
  degree-2 polynomials with `c2 = 1`; it uses an iterative work-stack walker
  with `READBACK_MAX_DEPTH` raised from 64 to 16 384.
- `scripts/horner_demo.sh`: cross-arm reproducer (in-process and Docker via
  the `bench-tcp` profile) over 10 demos × W ∈ {1, 2, 4, 8}, plus the locked
  dataset `results/horner_demo_2026-05-16.csv` (80 rows, 0 G1 mismatches, 0
  value errors).
- G1 confluence demonstration `docs/demos/horner-g1-demonstration.md`, with a
  rewritten limitations section describing the real envelope.

### Fixed

- Outside the readable envelope the decoder now returns an error instead of
  a silently wrong value.
- Tightened the oracle gates of the Horner pipeline tests; corrected the
  `c1` envelope in the demonstration document.

### Known limitations

- Polynomials of degree 3 or more need shared-form readback (SPEC-27 §5.1).
- Carry-overs from v0.20.0 (below): `vmrss=0` on Windows child processes and
  the empty-net fallback at very large N.

---

## [v0.20.0] — 2026-05-15 — stress curve and HornerCodec (D-014, D-015)

First formal release of the v2 line (successor to `v0.20.0-pre`).

### Added (D-014, infrastructure for the stress-curve campaign)

- Stress-curve campaign infrastructure: a cross-platform `MemoryProbe`,
  `StopRule` run aborter, `StressCurveDescriptor` in the bench suite with CLI
  support, a 4-column CSV schema extension, the `scripts/stress_curve.sh`
  orchestrator (in-process phase and a Docker phase), methodology page
  `docs/benchmarks/campaigns/stress-curve.md` and six dedicated integration
  tests. The N axis is capped at 10 M (`STRESS_CURVE_N_MAX`).
- Two locked datasets, `results/locked/v2_stress_curve_2026-05-15_optC`
  (in-process) and `results/locked/v2_stress_curve_2026-05-15_docker`, for
  `ep_annihilation` × W ∈ {seq, 1, 2, 4, 8} with N up to 10⁷. The dense
  allocation wall was confirmed at N = 10⁷: a fatal
  `DenseAllocationExceedsThreshold` in the Docker arm, and a silent
  empty-net fallback in the in-process arm (see Known limitations below).
  The anti-scaling of `ep_annihilation` under BSP was documented at
  N ≈ 3.16 M.

### Added (D-015, SPEC-27 v3 and HornerCodec)

- `Encoder`/`Decoder`/`Codec` traits with an `EncoderRegistry`; the
  `HornerCodec` encoder, decoder and `Codec` impl now back the default
  registry in place of the lambda codec.
- `horner_serial` oracle, `biguint_readback` module, and `MAX_CHURCH_NAT`
  validation in the Church arithmetic codec; a `count_valid_active_pairs`
  helper.
- CLI: dual-form `--encoder` / `--codec` flags (mutually exclusive) and an
  `encoders list` subcommand with `codecs list` as an alias.

### Fixed

- Tracing output goes to stderr, so it no longer contaminates CSV written to
  stdout.
- Stress-curve pipeline: stray `println!` output removed, real benchmark
  results plumbed through the dispatch, `--reps 1` passed correctly, and
  Windows (MSYS) path conversion handled in the Docker phase.
- Horner CLI pipeline hardening and bound checks.

### Known limitations

- On Windows Git Bash child processes `vmrss` is reported as 0; the
  in-process partition path has a silent empty-net fallback at very large N;
  `StopRule` does not capture OS-level OOM (see
  `docs/reviews/partition-empty-net-fallback.md`).

---

## [v0.20.0-pre] — 2026-05-05 — first v2 pre-release for LAN testing

The first pre-release of the v2 series. v2 is the rewrite that
introduces a transport abstraction, a new wire format with optional
zero-copy serialisation, an explicit delta protocol for cross-partition
state, streaming partition generation for huge nets, and a free-list
arena for memory reuse. This pre-release exists so the project can
collect Phase 3 LAN data on real-network hardware before the v0.20.0
stable cut.

### What is new in v2 versus the v1 line (v0.10.x)

- **Transport abstraction** (SPEC-17). Coordinator and worker no longer
  bind to TCP directly — they speak through a `Transport` trait, with
  TCP, Unix-socket, and in-memory `ChannelTransport` implementations.
  Tests now exercise wire-level behaviour without binding ports;
  switching protocols on a real LAN is a flag, not a rewrite.
- **Wire format v2 + optional zero-copy** (SPEC-18). The default wire
  is bincode + framing + CRC32. With `--features zero-copy` and the
  `--use-zero-copy` runtime flag, payloads ship as `rkyv` archives,
  trading bincode's encode/decode CPU cost for byte-aligned reads on
  high-bandwidth links. Wire format is gated by `PROTOCOL_VERSION`;
  current value is 7.
- **Delta protocol** (SPEC-19). Between rounds, workers ship only the
  border state that actually changed since the last commutation. v2 on
  TCP-localhost sends ~42 % fewer bytes per round than v1 did on the
  same workload. The full state still ships at round 0 (cold start)
  and on-demand reconstruction; only the steady-state rounds use
  deltas.
- **Streaming partition generation** (SPEC-21). The coordinator no
  longer materialises the full input net before partitioning — it
  partitions in chunks of `--chunk-size` agents, with `--max-pending-
  lifetime` controlling how long a deferred chunk may live in the
  pending queue before forced dispatch. This unblocks reduction on
  inputs that exceed coordinator RAM. Two `docker compose` profiles
  exercise both paths in CI: `bench-tcp` for streaming, `bench-tcp-
  eager` for the v1-equivalent eager path. The `streaming-no-recycle`
  cargo feature ships an alternative build that disables free-list
  recycling under streaming mode for diagnostic comparison.
- **Arena management** (SPEC-22 v2.4). `Net.free_list` is a LIFO of
  reusable agent slots populated by `remove_agent` and consumed by
  `create_agent`. A `SparseNet` representation backed by `HashMap`
  serves as a fallback when dense allocation would overflow the
  effective arena threshold (`max_live_id + 1 > 4 × live_agent_count`,
  the metric corrected by D-011 — see below). The `--recycle-policy`
  flag controls when recycling activates; `--representation` forces a
  particular layout for benchmarking.
- **Elastic grid** (SPEC-20). Workers can join and leave during a
  reduction. The coordinator tracks a hybrid in-process + remote
  worker set, accepts join requests within a windowed admission
  protocol (`--join-window-min-ms` / `--join-window-max-ms`), and
  retains finished partitions for late-joining workers
  (`--retain-partitions`). Mid-session catastrophic departure recovery
  is currently exercised by tests but not by locked benchmarks; flagged
  experimental outside `local` mode in guide 08.
- **Spec-Driven Development pipeline.** Every change goes through six
  stages: SPLITTING (task-splitter) → TESTS (test-generator) → DEV
  (developer, TDD RED→GREEN→REFACTOR) → REVIEW (reviewer) → QA
  (adversarial) → REFACTOR. The `sdd-pipeline` agent orchestrates
  stage transitions and pinning. See `docs/_archive/WORKFLOWS.md`.

### Bundles closed since v0.10.1

This section sketches what each bundle delivered. Numbering follows
the order they ran on `develop`; for full per-bundle narratives
see `docs/_archive/progress.md`.

- **D-005 — Worker-side `CommutationBatch.local_wiring`**
  (SPEC-19 §3.4 Shape A). Mint-then-wire ordering, `MalformedLocalWiring`
  error variant, `PROTOCOL_VERSION 2 → 3`. 11 of 12 G1 parity gate
  cases passed at Stage 3; the remaining asymmetric CON-DUP strict=false
  case was closed in Stages 4-6.
- **D-006 — Hybrid coordinator + elastic grid skeleton** (SPEC-20
  §3.1-3.3, Option A). The 12 LLM-authored Stage 3 commits required a
  full audit (14 CRITICAL + 23 HIGH bugs); REFACTOR shipped per-phase
  on top. The reclaim path was deliberately removed and
  `GridConfig.elastic_departure` defaults to `false`; full elastic
  reconstruct deferred to v2.1.
- **D-009 — SPEC-22 Arena Management.** `Net.free_list`, SparseNet,
  R22/R30 sparse threshold, R27 debug-assertion families, integration
  regression suite. 5 CRITICALs found by adversarial QA were resolved
  in Stage 6 (CompactSubnet wire format issue deferred to TASK-0595).
- **D-010 — SPEC-21 Streaming Generation.** Pull-dispatch FSM,
  `RequestWork`/`NoMoreWork` wire variants (PROTOCOL_VERSION 5→6),
  R10b Strategy A streaming gate, `BorderClean` precision recycling,
  `streaming-no-recycle` cargo feature. 4 CRITICAL + 5 HIGH QA findings
  resolved.
- **D-011 — Partition perf regression BLOCKER + final v2 baseline.**
  Empirical bisect identified `partition::helpers::build_subnet_with_
  config` threshold metric as wrong: `id_range > 4 × live_count`
  measured the planning range, not the actual arena memory. Result:
  every healthy partition was mis-routed to SPARSE, causing +83 % wall
  on `ep_con 5M w=2`. SPEC-22 amended to v2.4 (R22 metric →
  `effective_arena_size = max_live_id + 1`, R30 reworded). Two latent
  dense-path bugs surfaced during the fix and were closed: Bug 1
  (`freeport_redirects` not propagated; SC-001 second surface) and
  Bug 2 (`next_id = 0` causing cross-partition AgentId collision; I1
  violation post-merge). Defensive guards AF-2 (`Net::create_agent`
  fresh-allocation) and AF-3 (`merge::core::merge` collision check)
  added. Bench verified perf restored within noise (~1.11× v1 on
  ep_con 5M w=2 local). `CompactSubnet` now round-trips its `free_list`
  on the wire (`PROTOCOL_VERSION` 6 → 7, SPEC-19 R35a). Final TCP/Docker
  baseline locked at
  `results/locked/v2_d011_final_baseline_2026-05-04/`.
- **D-012 — Instrumentation Restore.** Three CSV columns surfaced as
  red flags in the D-011 cold post-mortem (`network_time_secs`,
  `compute_time_secs`, `mips_mean`) were structurally zero across all
  v2 datasets — not regressions of D-011, but pre-existing v2 refactor
  losses. TASK-0615 wired `Instant::now()` around recv/send sites in
  `protocol/coordinator.rs`. TASK-0616 had workers report per-round
  duration in `WorkerRoundStats.reduce_duration_secs` and the
  coordinator aggregates with **MAX** across workers (BSP critical-
  path; QA-D012-001 found that SUM produces `compute_time > wall_clock`
  for parallel workers). TASK-0618 traced the `mips_mean` literal zero
  to `scripts/bench_docker_v2.sh:283` Python-in-bash hardcode; patched
  to recompute from per-rep `total_interactions`. TASK-0617 also
  unblocked `cargo test --release` (was broken pre-D-011 by debug-only
  test imports + a non-exhaustive match for `WorkerIdMismatch`). The
  canonical post-D-012 baseline is now
  `results/locked/v2_post_d012_baseline_2026-05-05/`; sample headline
  decomposition: `ep_500k w=1` round 0 → wall 0.460 s = compute 0.10
  + network 0.39 + merge 0.04 + ~0.03 framing.

### Test floor

| Profile | v0.10.1 | v0.20.0-pre | Δ |
|---|---|---|---|
| `cargo test` (default debug) | 690 | 1798 | +1108 |
| `cargo test --features zero-copy` | n/a | 1842 | NEW |
| `cargo test --features streaming-no-recycle` | n/a | 1789 | NEW |
| `cargo test --release` | broken | 1740 | NEW (was uncompilable) |
| v1 inviolable floor (frozen on `v1-feature-complete`) | 690 | 690 | invariant |

### Known limitations and follow-ups carried into v0.20.0-pre

- **Sequential `mips_mean` still 0.000.** `total_interactions` is wired
  in the worker→coordinator path only; sequential `reduce_all` does not
  increment the counter. Tracked as `D-012-FU-SEQ-MIPS`. Cosmetic —
  does not affect distributed analysis.
- **`condup_expansion` floor effect.** At `N=1000 w=1` v2 reports
  ~54 ms while v1 reported ~2 ms. Setup-time asymmetry between
  sequential (which times generation) and distributed (which does not)
  is the dominant cause. Tracked as `D-011-FU-CONDUP`.
- **Bench subcommand has no real TCP path.** `relativist bench`
  hardcodes `Mode::Local`; the docker-compose `bench-tcp` /
  `bench-tcp-eager` profiles are the canonical TCP path for the
  benchmark harness. Tracked as `TASK-0620`.
- **`cfg(debug_assertions)` audit incomplete.** `TASK-0617` fixed four
  instances of debug-only symbols leaking into `#[cfg(test)]`-but-
  non-`debug_assertions` code; broader manifestations may still exist.
  Tracked as `TASK-0621`.
- **Hardening backlog.** D-013 inherits the SPEC-21/22 hardening
  follow-ups originally numbered D-011 before the BLOCKER 2026-05-04
  redirect consumed that slot. Inventory in `docs/reference/next-steps.md`.

### Specs added or amended in this release

| Spec | Status |
|---|---|
| SPEC-17 transport abstraction | new |
| SPEC-18 wire format v2 (optional zero-copy) | new; PROTOCOL_VERSION up to 7 |
| SPEC-19 delta protocol | new; CompactSubnet free_list deferred to TASK-0595 |
| SPEC-20 elastic grid | new (Reviewed v2; §3.1-3.3 shipped, full §3.4-3.6 reclaim deferred) |
| SPEC-21 streaming generation | new (Reviewed v2) |
| SPEC-22 arena management | new (Reviewed v2.4 after D-011 amendment) |
| SPEC-23..27 | drafted; not yet shipping |
| SPEC-01 invariants | amended (I3 → I3' Uniqueness via D-009 §3.8 A1) |
| SPEC-02 net representation | amended (Net::union via SPEC-20 §3.8 A7) |
| SPEC-04 partition | amended (R10a/R22 via SPEC-22 §3.8 A4) |
| SPEC-13 system architecture | amended (FSM via SPEC-20 §3.8 A5) |
| SPEC-18 wire format | amended (R28 + PROTOCOL_VERSION via SPEC-22 §3.8 A6) |
| SPEC-19 delta protocol | amended (R12a slot-id stability via SPEC-22 §3.8 A8) |

### How to use this pre-release

This pre-release is intended for **Phase 3 LAN testing on real
networked hardware**. It is not the v0.20.0 stable cut.

- `git checkout v0.20.0-pre` and follow `docs/benchmarks/phase-3-lan.md`
  for the dual-axis (bincode-only / zero-copy) protocol.
- All `--release` builds work; `cargo build --release --features zero-copy`
  builds the Axis 2 binary.
- File any LAN-specific issues in the GitHub tracker; they will be
  triaged for the v0.20.0 stable cut.

---

## [v0.11.0] — 2026-04-13 — worker daemon mode

### Added

- **Worker daemon mode** (`--daemon`, SPEC-16): a worker reconnects to the
  coordinator after each job completes, so a pool of workers can stay up
  across hundreds of sequential coordinator invocations (automated
  benchmark campaigns). Includes `Ctrl-C` signal handling and infinite
  connect retries in daemon mode.
- `scripts/bench_phase3_lan.sh`: Phase 3 campaign script for a LAN
  (Tailscale) setup.

### Changed

- Cargo workspace version bumped to 0.11.0; `tokio` gains the `signal`
  feature.

---

## [v0.10.1] — 2026-04-13 — v1 frozen baseline (last v1 release)

This is the formal v1 freeze. The branch `v1-feature-complete` and
the tag `v0.10.0-bench` capture the same commit; `v0.10.1` is a
trivial follow-up with the v1 phase 2 baseline data. Test floor: 690.
Frozen baseline lives at `results/locked/v1_local_baseline/`.

### Earlier v0.x releases

For the v0.2..v0.10 progression (initial reduction implementation,
file format work, deployment skeleton, security primitives, observability,
benchmarks suite, Church arithmetic), consult `git log v0.2.0..v0.10.1`
and the corresponding tag annotations on the GitHub release page. The
v1 line is now in maintenance mode; new work happens on `develop`.

[Unreleased]: https://github.com/andrade-filipe/relativist/compare/v0.23.0...HEAD
[v0.23.0]: https://github.com/andrade-filipe/relativist/compare/v0.22.0...v0.23.0
[v0.22.0]: https://github.com/andrade-filipe/relativist/compare/v0.21.0...v0.22.0
[v0.21.0]: https://github.com/andrade-filipe/relativist/compare/v0.20.0...v0.21.0
[v0.20.0]: https://github.com/andrade-filipe/relativist/compare/v0.20.0-pre...v0.20.0
[v0.20.0-pre]: https://github.com/andrade-filipe/relativist/compare/v0.11.0...v0.20.0-pre
[v0.11.0]: https://github.com/andrade-filipe/relativist/compare/v0.10.1...v0.11.0
[v0.10.1]: https://github.com/andrade-filipe/relativist/releases/tag/v0.10.1
