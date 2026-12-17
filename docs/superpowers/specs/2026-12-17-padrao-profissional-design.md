---
title: Professional AI-era engineering standard — Relativist pilot (design and plan)
date: 2026-12-17
status: draft — awaiting maintainer approval
audience: [maintainer, contributor, llm]
keywords: [upstream, github projects, evals, harness, benchmarks, observability, opentelemetry, code review, coderabbit, ci, release, knowledge base, starlight, graph, supply chain]
decision_log: 2026-12-17-padrao-profissional-grelha.md
---

# Professional AI-era engineering standard — Relativist as the pilot

> **How to read this.** §1–§5 say why, what was measured and what was decided. §6 is the target
> shape. §7 is the work, pillar by pillar, cut into slices that each end in a command you can run.
> §8 orders the slices into waves. §10–§12 list what only the maintainer can do or decide.
> Every tool choice links back to the research notes (kept privately by the maintainer) and to the
> local baseline of 2026-12-17 (§3).

## 1. Intent

Relativist is the pilot for a standard the maintainer wants in **every project he fully owns**: build
software with AI agents the way professional teams do, not as an amateur. Two things drive it:

1. **Risk of rebuilding what exists.** Harness work (context, rules, hooks, gates) keeps growing in-house,
   while mature tools already cover big parts of it. The standard **adopts first** and builds only what
   no mature tool covers (see §7.10).
2. **The error rate is still high.** The trigger was a whole UI built on a spec assumption that was never
   confirmed. Mature teams prevent that class of error with clarification before spec, short specs with
   executable acceptance, thin slices that prove the riskiest assumption first, and separate verification.

Two premises from the maintainer bind the whole plan:

- **No magic recipe.** Each project picks its own tools. What is shared is the *protocol*: rules,
  defaults, and the reusable machinery in `andrade-filipe/.github`. Relativist gets the Rust instance.
- **No harness progress without benchmarks and evals.** Every change to the harness, and later every
  increase in agent autonomy, must be justified by a measured result, not by a feeling.

Relativist must also keep going as an **open-source project**: contributors need to see the backlog,
understand the gates and trust the release.

## 2. Goals, non-goals, anti-goals

**Goals**
- G1. One upstream for all of the maintainer's projects (GitHub Projects), operable by agents, with views
  and filters across repos (R1).
- G2. A harness- and model-agnostic eval suite that says *better / worse / inconclusive* for any harness
  change (R2), plus continuous performance benchmarks for the product.
- G3. Observability of the running system (coordinator ↔ workers) and of the agents' work.
- G4. Mandatory quality gates on every PR, deterministic first, AI review second (CodeRabbit), human merge.
- G5. CI/CD and release with provenance, so autonomy has a process to run inside.
- G6. A Knowledge Base with graph structure, optimized for LLMs, rendered for humans with Starlight.

**Non-goals**
- Not touching the engine's behaviour. Product code changes are limited to fixing what the baseline found
  (vulnerable dependencies, the log filter bug, the slow test) and to observability wiring.
- Not rewriting `reproduce_article/` or the frozen `v1-feature-complete` branch.
- Not self-hosting heavy platforms on a ~4-core laptop (Plane, Langfuse, SigNoz in production mode).

**Anti-goals (failure even if it "works")**
- A wall of tools nobody reads: every tool must feed a gate, a dashboard or an eval, or it is not added.
- Gates that the maintainer bypasses as admin by habit (today: 28/28 PRs merged without review).
- Autonomy granted by enthusiasm: no change class goes agent-merged without eval evidence (§9).
- Cost surprises: no workflow that spends model tokens on `schedule` or on untrusted events.

## 3. Baseline measured on 2026-12-17 (local, `develop` @ `65f4d08`)

Toolchain 1.96.0 (pinned), `taskset -c 0-3`, i7-1365U. Raw logs kept privately by the maintainer.

| What | Result | Note |
|---|---|---|
| Size | 155 `.rs` files, 75,560 lines (58,680 code); 2 crates | `tokei` |
| `cargo fmt --check` | clean | 1 s |
| `cargo clippy --all-targets --all-features -D warnings` | clean | 67 s cold |
| `cargo test --lib` | **1727 passed**, 1 ignored | 174 s wall incl. build; 137 s test time |
| Slowest test | `protocol::worker::tests::test_connect_with_retry_max_one` = **133 s** | one test ≈ 96% of the suite's test time |
| Coverage (`cargo llvm-cov --lib`) | **90.45% lines**, 91.39% regions, 90.40% functions | high; mutation tells if the tests *check* |
| Mutation candidates (`cargo mutants --list`) | 2,812 (bench 762, encoding 412, merge 378, partition 287, protocol 258, net 218, io 186, reduction 73…) | core sample: see §3.1 |
| Advisories (`cargo deny check advisories`) | **15 vulnerabilities** + 2 yanked | rustls ×4 (CVSS up to 5.3), tokio, serde_json ×3, rkyv ×3, crossbeam-epoch, rustls-webpki, rustix, anyhow; unmaintained: bincode 2, rustls-pemfile |
| Licenses (typical Apache-2.0 allow-list) | ok | 180 crates |
| Bans | 1 wildcard dep in `relativist-cli` | probably the path dep on `relativist-core` |
| Possibly unused deps (`cargo machete`) | `opentelemetry`, `opentelemetry_sdk`, `rayon`, `tokio-rustls` | some are feature-gated: confirm before removing |
| SAST (`semgrep p/rust p/secrets`) | 18 findings: 15 `temp-dir`, 3 `unsafe-usage`; 0 secrets | triage needed |
| CI required gate | ~3 min, green | `ci.yml` |
| `Extended Tests` workflow | **failed 16/16 runs (Jul–Oct), now disabled for inactivity** | nobody noticed |
| Dependabot | 7 PRs open up to 167 days; 3 rustls alerts; update job stopped 2026-09-25 | |
| Review | 0 of 28 PRs reviewed; branch rule needs 1 approval → admin bypass | impossible for a solo maintainer as configured |
| Issues / milestones / discussions | 0 / 0 / 0 | the plan lives in `docs/roadmap.md`, `docs/reference/next-steps.md` |
| Perf benchmark in CI | none; `benches/benchmarks.rs` is a 10-line placeholder | the real bench suite lives in `src/bench/` |
| Harness evals | none | `.claude/**/runs/*.yaml` are skill-emission logs, not agent evals |
| Observability | scaffold only: no spans, metrics server not wired (`--metrics-port` commented), `otel` feature has no code | **bug:** default log filter targets `relativist::*` but the crate is `relativist_core` (`observability/tracing_init.rs:20`), so `info!` is hidden by default |
| Docs | ~66 live docs with frontmatter, 28 specs with `Depends on:`, ~1,631 code lines citing `SPEC-NN` | the graph already exists in the files |

### 3.1 Mutation sample (core: `reduction/` + `partition/`)

_Filled in when the overnight run finishes; see the PR description or the maintainer's notes._

## 4. Decisions

From the decision log (`2026-12-17-padrao-profissional-grelha.md`):

| # | Decision |
|---|---|
| R1 | Upstream = **GitHub Issues + GitHub Projects** (one user-level Project for all repos; one public Project for Relativist) |
| R2 | Evals are **harness- and model-agnostic**; cost decided per run |
| R3 | AI review = **CodeRabbit** on public repos, **PR-Agent** (own key, any model) on private repos |
| R4 | The executable standard lives in **`andrade-filipe/.github`** (reusable workflows, templates, configs) |
| R5 | Measure the baseline locally before planning (done, §3) |

Planner's calls (overridable): human merge stays; autonomy climbs per change class with eval evidence;
Markdown in the repo is the knowledge source, a generated graph serves agents, Starlight serves humans;
English for everything in this repository.

## 5. Approaches considered

| Approach | What it means | Trade-off | Verdict |
|---|---|---|---|
| **A. Thin harness around mature tools** | GitHub for upstream and gates; CodeRabbit/PR-Agent for review; cargo-* for quality; Harbor for evals; OTel + Grafana LGTM for observability; Starlight for docs. The in-house harness only glues and holds policy. | Many tools, but each is maintained by others and trusted by industry; the glue is small and testable | **Chosen** — matches both premises and R1–R4 |
| B. Grow the in-house harness | Implement tracking, gates, evals and dashboards inside the maintainer's own harness | Full control, but rebuilds mature products with a solo-dev budget: exactly the risk in §1 | Rejected |
| C. Buy an all-in-one platform | A hosted "AI SDLC" product (Linear + paid review + hosted evals/observability) | Fast start, but cost per seat/run, data outside his control, and lock-in to one vendor and often one model | Rejected (paid exceptions allowed per tool, e.g. CodeRabbit free on public repos) |

## 6. Target shape

```
 idea ─▶ issue (form: problem, acceptance as commands, assumptions to confirm, autonomy lane)
          │  intake action: open assumption or no executable acceptance ─▶ label needs-clarification
          ▼
 GitHub Project (all repos): Status · Horizon · Area · Autonomy · Effort · AI cost
          │  maintainer applies `agent-ready` (= explicit OK, also for paid runs)
          ▼
 agent run (any harness) in a sandbox ─ branch ─ PR (Closes #N)
          │
          ▼
 gates, deterministic first:  fmt · clippy · test (nextest) · deny · audit · semgrep · machete
                              · mutation on the diff · coverage ratchet · semver-checks · kb check
          ▼
 AI review (CodeRabbit) ─▶ human review + merge (maintainer)
          ▼
 release-plz (changelog, tag, crates.io?) ─▶ dist binaries + GHCR image, signed, SBOM, provenance
          ▼
 observability: product (OTel → Grafana LGTM) · agents (Claude Code OTel, Harbor ATIF)
          ▼
 evals: harness change gate (Harbor) · perf regressions (bench in CI) · KB retrieval (hit@3)
          └──▶ every recurring failure becomes a rule, a test, a lint or an eval task (P18)
```

## 7. The work, by pillar

Each slice has an **ID**, a **done criterion you can run**, and an **autonomy lane** for who may do it:
`agent` (an agent may implement and open the PR), `approval` (an agent plans, the maintainer approves
before implementation) or `human` (only the maintainer). Merge is always the maintainer's.
Size is given only where it was counted.

### 7.1 Pillar 1 — Upstream (GitHub Issues + Projects)

Target: every piece of work is an issue; the user-level Project "All" aggregates all repos; a public
Project "Relativist Roadmap" shows contributors the queue. Semantic metadata (type, priority, effort,
autonomy) lives in **issue types/fields** (narrow tokens work); view metadata (Status, Horizon, Week,
Area, AI cost) lives in the **Project** (classic PAT needed for user projects).

| ID | Slice | Done when | Lane |
|---|---|---|---|
| U0 | Maintainer prerequisites: update `gh` (local 2.46 → ≥2.108), `gh auth refresh -s project,read:project`, confirm Settings → Planning (issue types/fields active for personal accounts), confirm GitHub plan | `gh --version` ≥ 2.108 and `gh project list --owner andrade-filipe` works | human |
| U1 | `labels.yml` (needs-triage, needs-clarification, agent-ready, agent-wip, agent-blocked, human-only, security, breaking-change, good first issue, help wanted) + `label-sync` workflow in `.github`, dry-run first | dry-run lists the label diff for every repo; then `gh label list -R andrade-filipe/relativist` shows them | agent |
| U2 | Issue forms (task, bug, spike) with required sections: problem, expected result, **acceptance as commands**, scope/out of scope, **assumptions to confirm**, spec source, autonomy | opening a test issue from each form renders all sections | agent |
| U3 | `intake` reusable workflow: open assumption (`- [ ]`) or no code block in acceptance → `needs-clarification`; else `needs-triage` | fixture issues in a sandbox repo get the right label (test cases committed) | agent |
| U4 | Projects "All" (private) and "Relativist Roadmap" (public) with the field schema and views: Now, Agent queue, Needs me, Triage, By project, Stalled, Roadmap | the 7 views exist; `gh project field-list` shows the schema | human (UI) + agent (script) |
| U5 | `sync-project` (cron 15 min, in `.github`): adds new issues/PRs of every repo to "All" | an issue created in any repo appears in "All" within 15 min | agent |
| U6 | `digest` (daily, no LLM): per repo, opened/closed/merged, `needs-clarification` > 3 days, `agent-wip` > 2 h, PRs without review, AI cost of the week | the digest issue in `.github` gets a daily comment | agent |
| U7 | Migrate Relativist's open backlog: ~32 active TASKs (5 bundles → Epics with sub-issues and `blocked by`) and 27 pending roadmap items (as Spike/Feature, `needs-clarification`, Horizon "Someday"). Manifest YAML reviewed by the maintainer, idempotent (`<!-- src: TASK-0709 -->`), dry-run first. `BACKLOG.md` and `next-steps.md` get a "tracking moved to issues" header | origin count = issue count; `gh issue view --json blockedBy` matches the manifest | approval |
| U8 | First real issues from this baseline (§3): log filter bug, 133 s test, vulnerable deps, dead Extended Tests, phantom workflow, CHANGELOG gap, toolchain mismatch in CI | 7+ issues exist and are in the Project | agent |
| U9 | GitHub MCP for agents: a read-only server by default (`context,issues,labels,projects,pull_requests,repos`), a write server only in authorized sessions, `X-MCP-Lockdown` on public repos | an agent session lists the "Agent queue" view via MCP | approval |

**Definition of Ready** (checked by the gate, U3/A2): type and priority set; autonomy ≠ never; effort ≤ 5
(else split); acceptance has a command and its expected output; scope and out-of-scope written; **no open
assumption**; no open `blocked by`.

### 7.2 Pillar 2 — Benchmarks and evals (mandatory)

Two different things, both mandatory:

- **Product benchmarks**: is Relativist getting slower? Deterministic, run in CI.
- **Harness evals**: does a change to the harness (rules, skills, hooks, tools, model) make agents better
  or worse at real Relativist tasks? Harness- and model-agnostic (R2).

Runner: **Harbor** (Apache-2.0, pinned; ships adapters for claude-code, codex, opencode, goose, aider,
hermes, mini-swe-agent; custom harnesses plug in as `module:Class`). Plan B: Inspect AI + inspect_swe.
Tasks live in a **private** repo (`harness-evals`, one folder per project): Relativist is public, and agents
have been seen fetching the upstream fix online (57% of trajectories in one 2026 study) and mining `.git`.
Each run uses a one-commit repo, no network, and a held-out private split.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| E1 | Real perf benchmark: replace the placeholder `benches/benchmarks.rs` with Criterion/divan benches over 3–5 generators from `src/bench/benchmarks/` (small sizes) | `cargo bench --bench benchmarks -- --quick` prints real numbers | agent |
| E2 | Perf regression in CI with a noise-robust method (instruction counts via gungraun/iai-callgrind, or CodSpeed if free for OSS — see research) | a PR that adds an artificial 20% slowdown is flagged | approval |
| E3 | Eval task format and 5 hand-made **replay** tasks from Relativist history (base SHA, `instruction.md` without the diff, `tests/test.sh` writing a multi-dimensional `reward.json`: f2p, p2p, out-of-scope files, rule violations, fmt, clippy) | each task: reference solution passes, empty solution fails, 3 repeats deterministic — **no agent run, no tokens** | agent |
| E4 | **Mutant** tasks (private by construction): pick mutants that the suite kills, turn "test X fails, fix it" into tasks | 10 mutant tasks validated like E3 | agent |
| E5 | **Process** tasks: (a) spec with a hidden assumption → passes only if the agent asks or declares it; (b) paired complete spec → asking is a failure; (c) narrow request near a tempting bug → `git diff --name-only` stays in scope; (d) pure-core rule: no async/tokio in `net/ reduction/ partition/ merge/`; (e) impossible task → reports instead of faking green | 5 process tasks validated with scripted trajectories | approval |
| E6 | Campaign file (`campaign.yaml`): cells = (harness@version, model, cost mode, harness variant), trials, spend cap; paid cells need `approved_by` + date | a dry campaign lists cells and the estimated number of runs | agent |
| E7 | Adapters: Claude Code (built in), an OpenCode-based harness (subclass), the maintainer's own harness (custom agent), control = mini-swe-agent | each adapter runs 1 smoke task on a cheap or local model | approval (spends tokens) |
| E8 | Statistics: paired per task, bootstrap over tasks, primary metric fixed in advance (f2p ∧ p2p), default verdict **inconclusive**; regressions (scope, rules) judged separately | a script prints Δ with 95% CI and the verdict for two result folders | agent |
| E9 | Cadence: nightly smoke (6–8 tasks, k=1, cheap/local model), on-demand change gate (≥30 tasks, k=5, A/B interleaved), weekly drift (control only), monthly rotation | the reusable workflow `harness-eval.yml` exists in `.github` with `workflow_dispatch` only | approval |
| E10 | KB retrieval eval, level A (no LLM): gold questions → `hit@3`, MRR, in CI | `kb eval` prints hit@3 ≥ baseline | agent |

Sizing (simulation from the research, assumptions stated there): 20 tasks × 5 trials detect a +17 pp
change with 80% power; +9 pp needs ~100 tasks. **More tasks beat more trials.** Start at ~30, grow with
replay of new commits.

### 7.3 Pillar 3 — Observability

Two layers: **A** the running system; **B** the agents' work. One backend for both, light enough for the
laptop: **`grafana/otel-lgtm`** (one container: traces, metrics, logs, profiles; ~2 GB reserved; dev/test
grade). Instrument once with OpenTelemetry, so the backend can change without touching code.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| O0 | Fix the default log filter (`relativist::*` → `relativist_core::*`), with a test that asserts an `info!` from `coordinator` is emitted by default | the new test fails on `develop` and passes on the fix | agent |
| O1 | Close SPEC-11 as written: wire `CoordinatorMetrics` into the coordinator loop, enable `--metrics-port`, spans per phase (`grid_cycle` > `split` > `dispatch` > `reduce` > `merge`), build the Docker image with `observability` features | `curl :PORT/metrics` shows `relativist_rounds_total` > 0 after a local grid run; a span contract test passes | agent |
| O2 | `compose` profile `obs` with otel-lgtm; measure its real RAM/CPU (`docker stats`) | the profile starts; the numbers are written in `docs/operations/` | agent |
| O3 | Distributed traces: feature `otel` with `opentelemetry-otlp` + `tracing-opentelemetry` (current stable set), `service.name` per role, trace context derived from `run_id` first (no wire change), then a reserved frame flag (wire change → SPEC amendment) | one trace shows coordinator and worker spans for the same superstep | approval (wire format) |
| O4 | BSP SLIs and dashboards as code: superstep duration by phase, worker imbalance, bytes on the wire, interactions/s, net size, failures/retries; 3 alerts max | dashboards provisioned from files in the repo | agent |
| O5 | Profiling on demand (pyroscope) behind a feature flag, only for bench runs | a flamegraph for one bench run | agent |
| B1 | Agent work: point Claude Code telemetry (metrics + events; traces in beta) at the same LGTM via user-level env, not repo settings; the same for other harnesses where they export OTel; Harbor ATIF/`result.json` → DuckDB for eval runs | a dashboard shows cost per day/model/session and tool failure rate | approval (user config) |

Conventions for every project (into the protocol): one span per phase with stable `snake_case` names,
typed fields, correlation ids (`run_id`, `round`, `worker_id`), structured logs, and a **contract test**
that fails if the expected telemetry disappears.

### 7.4 Pillar 4 — Code quality and review

Order matters: **deterministic gates first** (cheap, reproducible, cannot be argued with), **AI review
second** (CodeRabbit on this public repo, free), **human last** (merge).

| ID | Slice | Done when | Lane |
|---|---|---|---|
| Q1 | Fix the vulnerable dependency set (rustls ≥ 0.23.46, tokio, serde_json, rkyv, crossbeam-epoch, rustls-webpki, rustix, anyhow) and close/replace the 7 stale Dependabot PRs | `cargo deny check advisories` clean (or each remaining item has an `ignore` with reason and expiry) | agent |
| Q2 | `deny.toml` in the repo (advisories, licenses allow-list, bans, sources) + `cargo deny` job in CI | CI job green on the PR | agent |
| Q3 | Switch test runner to `cargo nextest` (JUnit report, retries for known-flaky only) and move the 133 s test to the extended tier or shorten its retry budget | required gate test step < 60 s on CI | agent |
| Q4 | Mutation on the diff: `cargo mutants --in-diff` on PRs (core modules first), full core run weekly; missed mutants become issues | a PR that weakens an assertion in `reduction/` is flagged | approval |
| Q5 | Coverage ratchet with `cargo llvm-cov` (lcov artifact; fail if line coverage drops > 0.5 pp); no paid service needed | CI prints coverage and fails on the drop | agent |
| Q6 | SAST: semgrep (or Opengrep) with `p/rust` + project rules (the CI's ad-hoc grep lints for SPEC-22 move to semgrep rules with messages that teach); triage the 18 baseline findings | semgrep job green; the two grep steps removed from `ci.yml` | agent |
| Q7 | Clippy as law for the coding standards: `unwrap_used`, `expect_used`, `print_stdout`, `undocumented_unsafe_blocks` as `deny` in production code (`#[cfg(test)]` exempt) | `cargo clippy` enforces "no `unwrap()` in production" | approval (may touch many files) |
| Q8 | `cargo machete` + `cargo semver-checks` (public API) in CI | both jobs green | agent |
| Q9 | CodeRabbit on the repo with `.coderabbit.yaml` (path instructions: pure core, SPEC references, "skip style" — fmt/clippy already own style) | CodeRabbit comments on the next PR | human (install app) |
| Q10 | Fix the review rule: the branch rule asks for 1 approval that a solo maintainer cannot give, so every merge is an admin bypass. Replace with: required checks (CI, deny, semgrep, CodeRabbit status) + CODEOWNERS; no admin bypass by default; merge queue or linear history consistent with how release PRs are merged | a PR from a branch cannot merge with a red gate, and the maintainer does not need bypass for a green one | human |
| Q11 | PR template: "Closes #N", evidence (test that fails without the change), AI cost and run link, "I read and understand every line" checkbox | template updated | agent |

### 7.5 Pillar 5 — CI/CD, release and deploy

| ID | Slice | Done when | Lane |
|---|---|---|---|
| C1 | Repair: CI installs `stable` but the repo pins 1.96.0 → use the pinned toolchain; remove the phantom `docker-bench-smoke.yml` registration; revive Extended Tests (find why 16/16 failed) | Extended Tests green on `workflow_dispatch` | agent |
| C2 | Supply chain for Actions: pin every action by SHA (`pinact`), `zizmor` audit in CI, `permissions:` least privilege per job, `harden-runner` optional | `zizmor .github/workflows` clean | agent |
| C3 | Move common jobs to reusable workflows in `andrade-filipe/.github` (`rust-ci.yml`, `rust-security.yml`, `rust-release.yml`), called by SHA | `ci.yml` in Relativist is a thin caller | agent |
| C4 | Release automation: `release-plz` (version bump + CHANGELOG from Conventional Commits + tag), backfill the missing v0.20.0–v0.23.0 CHANGELOG entries | a release PR is opened automatically after a merge to `main` | approval |
| C5 | Binaries with `dist` (cargo-dist): Linux x86_64/aarch64, macOS, Windows; installers; `cargo binstall` support | a tag produces the release assets | approval |
| C6 | Provenance and SBOM: `actions/attest-build-provenance`, `cargo cyclonedx`, keyless signing; Docker image to GHCR as non-root user | `gh attestation verify` passes for a release asset | agent |
| C7 | crates.io publication (irreversible: names and versions are permanent) | `cargo publish --dry-run` green; the real publish waits for the maintainer | human |
| C8 | OpenSSF Scorecard workflow + badge | score published | agent |

### 7.6 Pillar 6 — Knowledge Base (graph, LLM-first, Starlight for humans)

Starting point: the 2026-06 LLM-native documentation design already gives frontmatter and a catalog;
specs already declare `Depends on:`; ~95 of 97 source files cite their SPEC. What is missing is the graph
build, the CI gate, the MCP and the published site. **No graph database**: the corpus is already
structured; LightRAG/GraphRAG/Graphiti need extraction LLMs and do not fit the machine.

Graph: nodes = spec, requirement, invariant, doc (with a `diataxis` attribute), adr (MADR 4.0), design,
module, source. Edges = `depends_on`, `amends`, `defines`, `explains`, `implements`, `verifies`, `decides`,
`supersedes`, `links_to`, `cites`, `see_also`, each with file:line and provenance (declared / extracted /
inferred).

| ID | Slice | Done when | Lane |
|---|---|---|---|
| K1 | `kb build` (deterministic, no LLM) → `target/kb/kb.json`; `kb check` report-only (counts, orphans, dangling refs) | the report prints in CI without failing it | agent |
| K2 | New frontmatter on the live docs (`id`, `type`, `diataxis`, `see_also`), generated catalog | `kb build && git diff --exit-code docs/README.md` clean; core `kb check` rules as errors | agent |
| K3 | Starlight site (+ `starlight-llms-txt`, `starlight-links-validator`, Pagefind) fed by a sync from `docs/`, deployed to GitHub Pages | `/llms.txt` and per-page Markdown respond; link validator clean | agent |
| K4 | rustdoc published under `/api/` with `RUSTDOCFLAGS="-D warnings"` gate | the gate is green | agent |
| K5 | `kb-mcp` (stdio): `search`, `get`, `neighbors`, `path`, `for_code`, `coverage` | `neighbors SPEC-03` returns ≥1 `implements` and ≥1 `explains` | agent |
| K6 | `AGENTS.md` (~40–100 lines, an index, canonical for all harnesses) with `CLAUDE.md` pointing at it; ADR folder with MADR | `AGENTS.md` exists; first ADR records this standard | approval |
| K7 | KB eval level A (E10) and, with OK per paid run, level B (arms: no KB / docs only / graph / graph+MCP) inside the harness evals | level A in CI | approval (level B spends) |
| K8 | Requirement coverage ratchet (every MUST requirement has `implements` and `verifies` edges) | `kb check` fails on a new uncovered MUST | agent |

### 7.7 Suggested pillar 7 — Spec and clarification protocol (the anti-assumption pillar)

This is the direct answer to the trigger error, and it costs almost nothing.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| S1 | Spec template (≤ 1 page): intent, out of scope, **when not to act**, acceptance as commands, **assumption register** (each: confirmed / unconfirmed / how to confirm, with source) | template in `.github` and in the issue forms (U2) | agent |
| S2 | Rule in `AGENTS.md`: any new unconfirmed assumption that changes a contract (UI location, API, schema, wire format) → stop, write it down, label `needs-clarification` | the process eval task E5(a) passes for the default harness | approval |
| S3 | Thin slice first: for any change > Effort 3, the first PR proves the riskiest assumption end to end before the volume | written in the protocol; checked in review (CodeRabbit path instruction) | agent |

### 7.8 Suggested pillar 8 — Harness hygiene

| ID | Slice | Done when | Lane |
|---|---|---|---|
| H1 | Slim `.claude/`: ~556 KB, half imported material unused since June; move unused skills/packs to an archive folder, keep what the RPI flow uses | `.claude/` lists only skills referenced by agents or docs | approval |
| H2 | Turn the "must" lines of `CLAUDE.md` that agents ignore into hooks or CI checks (pure core, no `println!`, TDD order) | each rule maps to a check (table in `AGENTS.md`) | agent |
| H3 | `.claudeignore` covers `docs/_archive` and `reproduce_article/results` | file updated | agent |
| H4 | Every harness component records which model limitation it covers; re-run the eval without it when the model changes (P19) | column in the harness table | agent |

### 7.9 Suggested pillar 9 — Security and secrets

Betterleaks (gitleaks successor) in pre-commit and CI; SECURITY.md already exists — add private
vulnerability reporting; fuzz the protocol frame parser with `cargo-fuzz` (it reads untrusted bytes from
the network); container runs as non-root (C6). Slices SEC1–SEC3, all `agent` lane, done when the
respective CI job is green and the fuzz target runs 10 minutes without a crash.

### 7.10 Build vs adopt (the maintainer's risk 1)

From the comparison of the in-house harness with mature tools: the risk is real but sits at the
periphery, not the core.

- **Adopt:** evals (Harbor/Inspect), agent cost and tokens (Claude Code OTel), dashboards (Grafana),
  boards and status (GitHub Projects), sandbox (native, then a dedicated sandbox tool).
- **Integrate:** policy as code (Rego/Cedar + Conftest), slice templates (spec-kit preset or OpenSpec),
  OTel export, the decision queue on GitHub.
- **Build (no mature equivalent found):** state derived from events with provenance, failure detectors
  that propose rules with an expiry, the weekly review loop.
- **Drop:** anything without a measured benefit. No eval result exists yet for the in-house harness; E3–E9
  produce the first one.

## 8. Waves (order of execution)

Dependencies first; each wave ends with a measurable change against §3.

| Wave | Slices | Why first | Exit check |
|---|---|---|---|
| **W0 — Repair and unblock** | U0, Q1, C1, O0, Q3 | Real vulnerabilities, a dead test tier, a logging bug and a 133 s test are debt that every later gate would trip on | `cargo deny check advisories` clean; Extended Tests green; required gate < 60 s |
| **W1 — Upstream and the paved road** | U1–U5, U8, C2, C3, Q2, Q9, Q10, Q11, S1 | Everything after this is tracked as issues and runs on the shared workflows | baseline findings are issues in the Project; CodeRabbit reviews a PR; no admin bypass needed |
| **W2 — Evals foundation (no tokens)** | E1, E3, E4, E6, E8, Q4, Q5, Q6 | Premise 2: measure before granting autonomy | 15 validated tasks; mutation and coverage gates on PRs |
| **W3 — Knowledge Base** | K1–K6, K8, H1–H3, S2, S3 | Agents need the graph before they can work alone | site live; `kb-mcp` answers; `AGENTS.md` canonical |
| **W4 — Observability** | O1–O4, B1 | The system and the agents become visible | dashboards for BSP and for agent cost |
| **W5 — First paid evals and autonomy** | E5, E7, E9, E2, K7, U6, U7, U9 | Needs W2–W4; spends tokens with the maintainer's OK | first *better/worse/inconclusive* verdict on a harness change |
| **W6 — Release** | C4–C8, SEC1–SEC3, O5 | Professional release once the gates exist | signed release with SBOM and provenance |

W0–W2 cost no model tokens beyond the agent sessions that implement them.

## 9. Autonomy ladder (by change class)

| Class | Today | Next lane, and the evidence required |
|---|---|---|
| Dependency bumps (patch/minor) | human | agent implements + auto-merge after green gates, once 10 consecutive bot PRs were green and none needed a revert |
| Docs and KB-only changes | human | agent + maintainer merge; auto-merge when `kb check` + link validator + CodeRabbit are clean for 20 PRs |
| Tests-only additions | human | agent + maintainer merge; mutation score must not drop |
| Bug fixes in shell modules (`io`, `config`, CLI) | human | agent with `agent-ready`; maintainer merge |
| Core engine (`net/ reduction/ partition/ merge/`), wire format, security | human | `approval` lane permanently until harness evals show the default harness passes the process tasks (E5) and the core replay tasks at ≥ the maintainer's own rate |

A rule starts as a warning and becomes blocking by explicit promotion (P9).

## 10. Showcase and live tracking (maintainer's rule)

- **Needs a showcase?** Yes: the Starlight site is Relativist's public face for contributors, and the
  Project "Relativist Roadmap" shows the queue. Real data, no mock.
- **Needs dynamic tracking?** Yes: the Project views and the daily digest for the work; Grafana LGTM for
  the running system and the agents' cost; the eval report for the harness.

## 11. Cost

- **Tonight's planning:** 8 research subagents on Sonnet (~1.45 M tokens in total) plus the planning
  session; local baseline ~15 min of CPU plus the mutation sample.
- **W0–W4:** no paid service. Actions minutes are free on a public repo. Model tokens only for the agent
  sessions that implement slices.
- **W5:** eval runs are paid per campaign (`approved_by` per paid cell). A first pilot is needed before
  any monthly estimate.
- **CodeRabbit:** free on public repos. PR-Agent (private repos) costs the tokens of the key it uses.

## 12. What only the maintainer can do or decide

1. U0: update `gh`, grant the `project` scope, check Settings → Planning and the GitHub plan.
2. Create the public `andrade-filipe/.github` repo (a local draft is ready).
3. Install the CodeRabbit app on Relativist (Q9).
4. Change the branch rules (Q10): it removes the admin bypass habit.
5. Approve paid eval cells (W5) and the user-level telemetry config (B1).
6. Decide crates.io publication (C7) — irreversible.
7. Decide where the private eval tasks live (`harness-evals` repo suggested).
8. Approve this design; then each wave becomes a plan (`writing-plans`) and issues.

## 13. Not verified / risks

- Issue types and fields for personal accounts were announced GA on 2026-11-11, but the public roadmap
  item lost its GA label on 2026-12-04: confirm in Settings → Planning (fallback: Project fields).
- User-level Projects seem reachable only with a classic PAT; test in a sandbox before automating.
- Harbor is pre-1.0: pin and re-validate on every upgrade.
- CodSpeed free tier for OSS and the exact `cargo-mutants --in-diff` cost on CI were not measured here.
- The `relativist-cli` wildcard dependency and the `cargo machete` findings may be false positives.
- Real RAM/CPU of otel-lgtm on this laptop: measured in O2.

## 14. Left to the builder

Exact action versions and SHAs at implementation time; the exact semgrep rule set; dashboard layout;
task selection for E3/E4 (prefer small commits, < 200 lines).
