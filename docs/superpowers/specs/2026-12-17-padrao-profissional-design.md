---
title: Professional AI-era engineering standard — Relativist pilot (design and plan)
date: 2026-12-17
status: approved — W0 to W2 carried out under it; where it stands is in docs/current-phase.md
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

1. **Risk of rebuilding what exists.** Custom harness work (context, rules, hooks, gates) keeps growing,
   while mature tools already cover big parts of it. The standard **adopts first** and builds only what
   no mature tool covers (see §7.12).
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
| Slowest test | `protocol::worker::tests::test_connect_with_retry_max_one` = **133 s** locally | **Cause found:** it connects to `127.0.0.1:1`; under WSL2 mirrored networking a closed loopback port drops instead of refusing, so the connect waits for the kernel SYN timeout (~127 s, `tcp_syn_retries=6`). Likely instant on GitHub runners. **Real product gap behind it:** `TcpTransport::connect` has no connect timeout (`protocol/tcp.rs:125`), so a worker facing an unreachable coordinator blocks ~2 min per attempt |
| Coverage (`cargo llvm-cov --lib`) | **90.45% lines**, 91.39% regions, 90.40% functions | high; mutation tells if the tests *check* |
| Mutation candidates (`cargo mutants --list`) | 2,812 (bench 762, encoding 412, merge 378, partition 287, protocol 258, net 218, io 186, reduction 73…) | core sample: see §3.1 |
| Advisories (`cargo deny`) | **15 errors = 12 vulnerabilities + 1 unsound (tokio) + 2 unmaintained** (bincode 2, rustls-pemfile); 2 yanked warnings (fastrand, pin-project-lite) | vulnerabilities: rustls ×4 (CVSS up to 5.3), serde_json ×3, rkyv ×3, crossbeam-epoch, rustls-webpki. **bincode is the wire format and has no safe upgrade**: needs an `ignore` with reason and expiry, or a wire-format decision |
| Advisories (`osv-scanner`, second opinion) | 17 vulnerabilities: 0 critical, 0 high, 2 medium, 2 low, 13 unrated | adds rustix and anyhow, which cargo-deny did not flag |
| Licenses | ok **under a proposed policy**, not the repo's (the repo has no `deny.toml`) | 180 crates; 5 allow-list entries unused |
| Bans | 1 wildcard: the path dependency `relativist-cli → relativist-core` | fix with `allow-wildcard-paths = true` |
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

`cargo mutants` cannot run on the repo as it is: its unmutated baseline times out on the 133 s test
(local). The sample ran with `-- --skip test_connect_with_retry` (360 mutants, `-j 2`).
Q4 and E4 depend on fixing that test or keeping the skip.

| Outcome | Count |
|---|---|
| caught | 251 |
| **missed** | **79** |
| unviable | 29 |
| timeout | 1 |
| **mutation score** (caught / (caught + missed)) | **76%**, against 90% line coverage |
| wall time | 2 h 07 min for 360 mutants, `-j 2`, 4 cores (≈ 21 s per mutant) |

Where the survivors are: `partition/streaming.rs` 22, `partition/types.rs` 11, `reduction/engine.rs` 9,
`partition/remap.rs` 9, `partition/helpers.rs` 9, `partition/compact.rs` 8, `reduction/rules.rs` 7,
`partition/split.rs` 4. Patterns: the interaction counters in `reduce_n`/`reduce_border_once`
(`+=` → `-=`/`*=` survive: no test asserts the stats), `&&` → `||` guards in `interact_anni`/
`interact_eras` (survive: either an untested guard or an equivalent mutant — triage needed), and
border-id arithmetic in `PartitionPlan::allocate_border_ids`. Consequences for the plan: a full core run
is a **scheduled** job (≈ 2 h locally), never a PR gate; the 79 survivors are the seed of test-hardening
issues; the score is the number Q4 must not let drop.

## 4. Decisions

From the decision log (`2026-12-17-padrao-profissional-grelha.md`):

| # | Decision |
|---|---|
| R1 | Upstream = **GitHub Issues + GitHub Projects** (one user-level Project for all repos; one public Project for Relativist) |
| R2 | Evals are **harness- and model-agnostic**; cost decided per run |
| R3 | AI review = **CodeRabbit** on public repos, **PR-Agent** (own key, any model) on private repos |
| R4 | The executable standard lives in **`andrade-filipe/.github`** (reusable workflows, templates, configs) |
| R5 | Measure the baseline locally before planning (done, §3) |

P5, P9, P18 and P19 below are numbers in the maintainer's private list of principles; the sentence that cites each
one states what it asks for.

Planner's calls (overridable): human merge stays; autonomy climbs per change class with eval evidence;
Markdown in the repo is the knowledge source, a generated graph serves agents, Starlight serves humans;
English for everything in this repository.

## 5. Approaches considered

| Approach | What it means | Trade-off | Verdict |
|---|---|---|---|
| **A. Thin harness around mature tools** | GitHub for upstream and gates; CodeRabbit/PR-Agent for review; cargo-* for quality; Harbor for evals; OTel + Grafana LGTM for observability; Starlight for docs. A thin custom layer only glues and holds policy. | Many tools, but each is maintained by others and trusted by industry; the glue is small and testable | **Chosen** — matches both premises and R1–R4 |
| B. Build a custom harness | Implement tracking, gates, evals and dashboards from scratch | Full control, but rebuilds mature products with a solo-dev budget: exactly the risk in §1 | Rejected |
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
 gates, deterministic first (layers in §7.10):
   required on every PR : fmt · clippy · lib tests · deny (licenses/bans/sources) · semgrep · branch-policy
   informative on PR    : coverage delta · mutation on the diff · kb check (report mode)
   scheduled            : deny advisories (opens an issue) · full core mutation · extended tests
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

### 7.0 Operating model (answers to the builder review)

- **Branch model stays GitFlow-lite** (`feature/*` → `develop` → `main` via `release/*`), as enforced by
  `branch-policy.yml`. Rules (Q10) apply to `develop` and `main`. GitHub's native merge queue is only for
  organization repos, so it is out. Release automation must fit the model: release-plz with
  `pr_branch_prefix = "release/"`, base `main` — decided in W1, built as a spike first (C4).
- **Identities.** Agents open PRs under a **separate identity** (a GitHub App or a machine account), never
  as the maintainer, so his review is a real review and CODEOWNERS means something. Cross-repo automations
  (`sync-project`, `digest`, `label-sync`) run only in `andrade-filipe/.github`, which holds the one classic
  PAT as a repo secret; they trigger only on `schedule`/`workflow_dispatch`, never on events from forks.
  *Which identity (App vs machine account) is the maintainer's call (§12).*
- **Where evals run.** On the maintainer's laptop (Harbor needs Docker; Docker Desktop must be running),
  not on GitHub runners: tasks are private and runs may spend tokens. The nightly smoke uses a local model
  only (zero token cost) or does not run; paid cells are always manual (`campaign.yaml` + `approved_by`).
  The harnesses under test are named in the private eval repo, not here.
- **Scope of this plan.** Relativist + the `.github` repo. Label sync and Project sync start with
  Relativist only; rolling out to the other repos (and PR-Agent on private ones) is a later wave (W7) once
  the pilot has numbers.
- **Approval lane, concretely.** The agent posts its plan on the issue and labels `agent-blocked`; the
  maintainer approves by re-applying `agent-ready` (the label is the auditable OK). Approvals are batched
  into one review point per wave, so agent-lane slices go first inside each wave.
- **crates.io is undecided (C7).** Until then: release-plz with `publish = false` (tags + changelog only),
  no `cargo-semver-checks` gate.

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
| U8 | First real issues from this baseline (§3): log filter bug, missing connect timeout, vulnerable deps + bincode decision, dead Extended Tests, phantom workflow, CHANGELOG gap (v0.20–v0.23), semgrep triage | 7+ issues exist and are in the Project | agent |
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
Tasks live in a **private** repo (`evals`, one folder per project): Relativist is public, and agents
have been seen fetching the upstream fix online (57% of trajectories in one 2026 study) and mining `.git`.
Each run uses a one-commit repo, no network, and a held-out private split.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| E1 | Real perf benchmark: replace the placeholder `benches/benchmarks.rs` with Criterion/divan benches over 3–5 generators from `src/bench/benchmarks/` (small sizes) | `cargo bench --bench benchmarks -- --quick` prints real numbers | agent |
| E2 | Perf regression in CI with a noise-robust method (instruction counts via gungraun/iai-callgrind, or CodSpeed if free for OSS — see research) | a PR that adds an artificial 20% slowdown is flagged | approval |
| E3 | Eval task format and 5 hand-made **replay** tasks from Relativist history. The format and the grading are kept in the private repo | each task: reference solution passes, empty solution fails, 3 repeats deterministic — **no agent run, no tokens** | agent |
| E3b | Grow to **≥30 tasks** before the first verdict: more replay tasks from small commits (~160 candidates add tests; ~27 are `fix`) | 30 validated tasks in the private repo | agent |
| E4 | **Mutant** tasks: a small defect injected in the core that the agent has to find and fix. How they are picked is kept in the private repo | 10 mutant tasks validated like E3 | agent |
| E5 | **Process** tasks: they measure how an agent works, not only whether the code is right. What each one checks is kept in the private repo | 5 process tasks validated with scripted trajectories | approval |
| E6 | Campaign file (`campaign.yaml`): cells = (harness@version, model, cost mode, harness variant), trials, spend cap; paid cells need `approved_by` + date | a dry campaign lists cells and the estimated number of runs | agent |
| E7 | Adapters, two first: Claude Code (built in) + control (mini-swe-agent). Other harnesses only after the first verdict | each adapter runs 1 smoke task on a cheap or local model | approval (spends tokens) |
| E8 | Statistics: paired per task, bootstrap over tasks, primary metric fixed in advance (in the private repo), default verdict **inconclusive**; regressions judged separately | a script prints Δ with 95% CI and the verdict for two result folders | agent |
| E9 | Cadence, all on the laptop: nightly smoke only with a local model (6–8 tasks, k=1, zero token cost); on-demand change gate (≥30 tasks, k=5, A/B interleaved, paid cells approved); weekly drift (control only); monthly rotation | a `campaign.yaml` per cadence in the private eval repo; the change gate is the required step before merging any harness change | approval |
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
| O5 | *(deferred: no gate, dashboard or eval needs it yet)* Profiling on demand (pyroscope) for bench runs | a flamegraph for one bench run | agent |
| B1 | Agent work: point Claude Code telemetry (metrics + events; traces in beta) at the same LGTM via user-level env, not repo settings; the same for other harnesses where they export OTel; Harbor ATIF/`result.json` → DuckDB for eval runs | a dashboard shows cost per day/model/session and tool failure rate | approval (user config) |

Conventions for every project (into the protocol): one span per phase with stable `snake_case` names,
typed fields, correlation ids (`run_id`, `round`, `worker_id`), structured logs, and a **contract test**
that fails if the expected telemetry disappears.

### 7.4 Pillar 4 — Code quality and review

Order matters: **deterministic gates first** (cheap, reproducible, cannot be argued with), **AI review
second** (CodeRabbit on this public repo, free), **human last** (merge).

| ID | Slice | Done when | Lane |
|---|---|---|---|
| Q0 | Check the 133 s test on a GitHub runner (one `workflow_dispatch` run with `--nocapture` timing) before changing anything; then fix the real gap: a connect timeout in `TcpTransport::connect` (test-first: a test that connects to a blackholed address must fail within the timeout) | the test takes < 2 s locally too, and a new test proves the timeout | agent |
| Q1 | Fix the vulnerable set: `cargo update -p rustls` (≥ 0.23.46; Dependabot #34 only reaches 0.23.41), serde_json, rkyv, crossbeam-epoch, rustls-webpki, tokio (unsound); record bincode 2 + rustls-pemfile as `ignore` with reason and expiry, and open a decision issue on the wire format; close the 7 stale Dependabot PRs | `cargo deny check advisories` clean except the documented ignores | agent (bincode decision: human) |
| Q2 | Repo `deny.toml` with the proposed policy (`allow-wildcard-paths = true`); **replace** the existing `cargo audit` job. `licenses`, `bans`, `sources` are required on PRs; `advisories` runs on a schedule and opens an issue, because a new advisory is independent of the PR (as `ci.yml` already says) | required job green; the scheduled job opens an issue on a test advisory | agent |
| Q3 | Switch the runner to `cargo nextest` ≥ 0.9.150 (JUnit report; keep `cargo test --doc`, nextest does not run doctests). nextest does not speed this suite up (139 s vs 137 s); Q0 does | CI shows JUnit results | agent |
| Q4 | Mutation on the diff, **informative**: `cargo mutants --in-diff` on PRs (core modules first; needs Q0 or the skip); full core run weekly (scheduled); missed mutants become issues | a PR that weakens an assertion in `reduction/` gets a comment naming the surviving mutant | approval |
| Q5 | Coverage with `cargo llvm-cov`, **informative first** (comment with the delta), promoted to a ratchet (fail on a drop > 0.5 pp) after a few green weeks; no paid service | CI comments the coverage delta | agent |
| Q6 | SAST: semgrep (or Opengrep) with `p/rust` + project rules (the CI's ad-hoc grep lints for SPEC-22 move to semgrep rules with messages that teach); triage the 18 baseline findings | semgrep job green; the two grep steps removed from `ci.yml` | agent |
| Q7 | Clippy as law for the coding standards: `unwrap_used`, `expect_used`, `print_stdout`, `undocumented_unsafe_blocks` as `deny` in production code (`#[cfg(test)]` exempt) | `cargo clippy` enforces "no `unwrap()` in production" | approval (may touch many files) |
| Q8 | `cargo machete` in CI (confirm the 4 findings: some are feature-gated). `cargo semver-checks` **only after** the crates.io decision (C7) | machete job green | agent |
| Q9 | CodeRabbit on the repo with `.coderabbit.yaml` (path instructions: pure core, SPEC references, "skip style" — fmt/clippy already own style) | CodeRabbit comments on the next PR | human (install app) |
| Q10 | Fix the review rule on `develop` and `main`: the rule asks for 1 approval that a solo maintainer cannot give, so every merge is an admin bypass. Replace with: the **required** checks of §7.10 + CODEOWNERS (the maintainer reviews PRs opened by the agent identity, §7.0); no admin bypass by default; linear-history setting made consistent with how release PRs are merged (today #26/#28 used merge commits) | a PR cannot merge with a red required check, and the maintainer does not need bypass for a green one | human |
| Q11 | PR template: "Closes #N", evidence (test that fails without the change), AI cost and run link, "I read and understand every line" checkbox | template updated | agent |

### 7.5 Pillar 5 — CI/CD, release and deploy

| ID | Slice | Done when | Lane |
|---|---|---|---|
| C1 | Repair: find why Extended Tests failed 16/16 (run `cargo test` in full locally first; the baseline only ran `--lib`), revive it on a schedule; remove the phantom `docker-bench-smoke.yml` registration; drop the redundant `stable` toolchain install (rustup already honours `rust-toolchain.toml`) | Extended Tests green on `workflow_dispatch` | agent |
| C2 | Supply chain for Actions: pin every action by SHA (`pinact`), `zizmor` audit in CI, `permissions:` least privilege per job, `harden-runner` optional | `zizmor .github/workflows` clean | agent |
| C3 | Move common jobs to reusable workflows in `andrade-filipe/.github` (`rust-ci.yml`, `rust-security.yml`, `rust-release.yml`), called by SHA | `ci.yml` in Relativist is a thin caller | agent |
| C4 | Release automation **spike** (decided in W1, built in W6): `release-plz` with `pr_branch_prefix = "release/"`, base `main`, `publish = false` until C7; backfill the missing v0.20.0–v0.23.0 CHANGELOG entries. The existing `release.yml` (tag `v*`, Linux + Windows builds) stays until C5 replaces it | on a fork/sandbox, a merge produces a `release/*` PR that passes `branch-policy` | approval |
| C5 | Binaries with `dist` (cargo-dist) replacing `release.yml`: Linux x86_64/aarch64, macOS, Windows; installers; `cargo binstall` support | a tag produces the release assets | approval |
| C6 | Provenance and SBOM on the existing `release.yml`/`docker.yml`: `actions/attest-build-provenance` (the SLSA generator was archived on 2026-12-02), `cargo cyclonedx`; GHCR image as non-root user | `gh attestation verify` passes for a release asset | agent |
| C7 | crates.io publication (irreversible: names and versions are permanent) | `cargo publish --dry-run` green; the real publish waits for the maintainer | human |
| C8 | ~~OpenSSF Scorecard~~ — **cut**: a badge that feeds no gate, dashboard or eval | — | — |

### 7.6 Pillar 6 — Knowledge Base (graph, LLM-first, Starlight for humans)

**Decision (maintainer, 2026-12-17): the SDD format is retired.** Relativist was built with Spec-Driven
Development. In hindsight the specs grow context too much: they are verbose, hard for humans and for the
AI to read, and expensive in tokens. Since Relativist is the exemplar repo, its whole SDD corpus is
**consumed and turned into Knowledge Base nodes** (§7.6.1), and the old format is discarded from the live
tree. Git history (plus an archive tag) keeps every word.

What the KB inherits: the 2026-06 LLM-native design (frontmatter, catalog) and the dependency structure the
specs already declare; ~95 of 97 source files cite a SPEC, so the code↔knowledge links exist and must be
carried over. **No graph database**: the corpus is structured; LightRAG/GraphRAG/Graphiti need extraction
LLMs and do not fit the machine.

Graph: nodes = **concept** (what and why, incl. theory), **contract** (an externally observable promise:
wire format, public API, CLI, file formats), **invariant** (a property that must always hold, each linked
to the test that checks it), **decision** (ADR, MADR 4.0), **guide** (how-to / operations), **module**,
**source**. Edges = `depends_on`, `defines`, `explains`, `implements`, `verifies`, `decides`, `supersedes`,
`links_to`, `see_also`, each with file:line and provenance (declared / extracted / inferred). Retired SPEC
IDs survive only as `aliases` on the nodes that replace them, so the ~1,731 `SPEC-NN` references in the code
keep resolving until they are rewritten.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| K0 | **Adopt-before-build check** (one afternoon): can an existing tool produce the graph from these files — graphify (already in the maintainer's toolbox), tracey/duvet (requirement ↔ code coverage), Context7/GitMCP (docs over MCP for public repos)? Build only the thin rules no tool covers | a short ADR records adopt/build per piece | agent |
| K1 | `kb build` (deterministic, no LLM) → `target/kb/kb.json`; `kb check` report-only (counts, orphans, dangling refs) | the report prints in CI without failing it | agent |
| K2 | New frontmatter on the live docs (`id`, `type`, `diataxis`, `see_also`), generated catalog | `kb build && git diff --exit-code docs/README.md` clean; core `kb check` rules as errors | agent |
| K3 | Starlight site (+ `starlight-llms-txt`, `starlight-links-validator`, Pagefind) fed by a sync from `docs/`, deployed to GitHub Pages | `/llms.txt` and per-page Markdown respond; link validator clean | agent |
| K4 | rustdoc published under `/api/` with `RUSTDOCFLAGS="-D warnings"` gate | the gate is green | agent |
| K5 | *(deferred until K7 level A shows retrieval value)* `kb-mcp` (stdio): `search`, `get`, `neighbors`, `path`, `for_code`, `coverage` | `neighbors invariant/strong-confluence` returns ≥1 `implements` and ≥1 `verifies` | agent |
| K6 | `AGENTS.md` (~40–100 lines, an index, canonical for all harnesses) with `CLAUDE.md` pointing at it; ADR folder with MADR | `AGENTS.md` exists; first ADR records this standard | approval |
| K7 | KB eval level A (E10) and, with OK per paid run, level B (arms: no KB / docs only / graph / graph+MCP) inside the harness evals | level A in CI | approval (level B spends) |
| K8 | *(deferred, same condition as K5)* Coverage ratchet: every contract and invariant has `implements` and `verifies` edges | `kb check` fails on a new uncovered contract or invariant | agent |

### 7.6.1 Retiring SDD: consuming the specs into the Knowledge Base

**The corpus, measured (2026-12-17):**

| Source | Files | Words | ≈ Tokens | Fate |
|---|---|---|---|---|
| `docs/specs/` (SPEC-00…27) | 29 | 212,728 | ~280 k | **distilled** into KB nodes, then removed from the tree |
| — of which normative requirements (`**Rn.**`) | — | 1,044 requirements | — | each is mapped: contract, invariant, test, or dropped with a reason |
| `docs/_archive/` (backlog, QA, reviews, handoffs, plans, SDD agents) | 1,146 | 1,256,349 | ~1.7 M | **not migrated**. Decisions still in force are mined into ADRs; the rest is history: removed from the tree |
| Live docs (`architecture`, `reference`, `guides`, `operations`, `benchmarks`, `theory`, `analysis`, `demos`) | 28 | ~38,500 | ~50 k | rewritten into KB node types; the benchmark campaign data stays |
| `.claude/` (RPI + SDD-era agents, skills, packs) | 30 | 20,832 | ~28 k | harness: rewritten to read the KB (a harness change, measured against the W2 baseline) |
| `reproduce_article/`, `docs/article_read_only/` | — | — | — | **untouched**: frozen evidence of the published article |

Size target: the whole live knowledge ≤ **~40 k words** (≈ 80% less than the specs alone), with no loss of
a contract or invariant. The target is a hypothesis; M6 measures it.

**How a spec becomes knowledge:**
- the *why* and the theory → a **concept** node, short;
- what other code or users rely on (wire bytes, public API, CLI flags, file formats) → a **contract** node,
  precise, with examples;
- what must always hold (strong confluence, G1 `reduce_all ≅ run_grid`, pure core, …) → an **invariant**
  node, each pointing at the test (or proptest) that checks it — **tests are the executable spec**;
- design choices with alternatives → a **decision** (ADR);
- requirements that only restate what the code obviously does → **dropped**, with the reason in the
  migration ledger. The code and its tests are the source of truth for behaviour; the KB holds what the
  code cannot say.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| M0 | Freeze and tag: `git tag sdd-archive-2026-12` on `develop` before anything moves; `docs/specs/README.md` says "retired, being migrated" | the tag exists on GitHub | agent |
| M1 | Node templates (concept, contract, invariant, decision, guide) with frontmatter (`id`, `type`, `aliases`, `modules`, `verified_by`, `depends_on`) and a **migration ledger** format: one row per old requirement → node / test / dropped + reason | templates + ledger schema committed; `kb check` validates them | agent |
| M2 | **Pilot on one cluster**: SPEC-02 (net) + SPEC-03 (reduction) + their invariants from SPEC-01. Distil, fill the ledger, link tests | ledger covers 100% of the pilot's requirements; gold questions (M5) answer as well from the new nodes as from the old specs; words and tokens before/after recorded | approval |
| M3 | The maintainer reviews the pilot: the shape of the nodes and a sample of the "dropped" rows | his OK on the pilot | human |
| M4 | Roll out by cluster, in dependency order: core (00, 01, 04, 05) → protocol (06, 17, 18, 19) → distribution (13, 15, 16, 20, 24) → data (12, 14, 21, 22, 23, 27) → ops (07, 08, 09, 10, 11) → product (25, 26). One PR per cluster; the agent that writes does not verify (P5) | each cluster's PR passes M5 and `kb check` | agent (per cluster, after M3) |
| M5 | **Verification eval** (premise 2): ~60 gold questions written from the old specs by one agent; answered from the old corpus and from the new KB by another; graded against the source. Also counts the tokens read to answer | new KB accuracy ≥ old, with fewer tokens; any lost answer becomes a fix before merge | agent (eval) |
| M6 | Mine `docs/_archive/` for decisions still in force → ADRs (only those; expect tens, not hundreds) | ADR list reviewed by the maintainer | approval |
| M7 | Rewire code references: `SPEC-NN` comments → node IDs (mechanical, scripted, one PR); aliases stay as a fallback | `grep -r "SPEC-[0-9]" src` returns 0, or only documented aliases | agent |
| M8 | Retire the old format from the live tree: remove `docs/specs/`, `docs/_archive/`, the SDD agents/packs in `.claude/`; update `CLAUDE.md`/`AGENTS.md`, `CONTRIBUTING.md`, `docs/README.md` and the RPI agents to read the KB | tree free of SDD artefacts; the harness eval (W2 baseline vs now) shows *better* or *inconclusive*, never *worse* | approval |

Order: M0–M1 right after K0/K1 (W2), the pilot M2–M3 in W2, the rollout M4, M5, the part of M6 that W3b needs
and M8 in W3b, after the site of W3a (built on the new nodes, not on the old specs). M7 and the rest of M6 have no date.

### 7.7 Suggested pillar 7 — Spec and clarification protocol (the anti-assumption pillar)

This is the direct answer to the trigger error, and it costs almost nothing.

| ID | Slice | Done when | Lane |
|---|---|---|---|
| S1 | Spec template (≤ 1 page): intent, out of scope, **when not to act**, acceptance as commands, **assumption register** (each: confirmed / unconfirmed / how to confirm, with source) | template in `.github` and in the issue forms (U2) | agent |
| S2 | Rule in `AGENTS.md`: any new unconfirmed assumption that changes a contract (UI location, API, schema, wire format) → stop, write it down, label `needs-clarification` | the process eval tasks (E5) pass for the default harness | approval |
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

### 7.10 Gate layers and their measured cost

A gate is **required** (blocks merge), **informative** (comments on the PR, never blocks), or
**scheduled** (runs on a timer and opens an issue). New gates start informative and are promoted to
required only by an explicit decision after a few green weeks (P9). Costs are local (4 cores, WSL2);
GitHub runners will differ — measure on the first CI run.

| Gate | Layer | Local cost measured 2026-12-17 |
|---|---|---|
| fmt | required | 1 s |
| clippy `-D warnings` | required | 67 s cold |
| lib tests (`--lib`) | required | 137 s test time, of which 133 s is one test (Q0); ~4 s without it |
| doctests | required | not measured |
| deny licenses/bans/sources | required | < 1 s after metadata |
| semgrep (`p/rust` + project rules) | required after triage | 7 s |
| branch-policy | required | existing |
| CodeRabbit | informative (comments) | free on public repos |
| coverage delta (llvm-cov) | informative → required ratchet later | 189 s |
| mutation on the diff (`--in-diff`, core only) | informative | baseline build 48 s + tests 25 s (with the skip); per-diff cost to measure |
| kb check | informative (report mode) | not built yet |
| deny advisories, osv-scanner | scheduled (daily) | 3 s |
| full core mutation | scheduled (weekly) | ≈ 2 h 07 min for 360 mutants (§3.1) |
| extended tests | scheduled (nightly) | not measured (C1) |
| machete | informative | < 1 s |

### 7.11 Cut or deferred (anti-goal: no tool that feeds nothing)

Cut: C8 (Scorecard badge). Deferred with a trigger: Q8 semver-checks (after C7), O5 profiling (when a perf
regression needs a "why"), K5 `kb-mcp` and K8 coverage ratchet (after K7 level A shows value), the
other-harness adapters in E7 (after the first verdict), O3/O4/B1 (after O2 measures the real RAM/CPU of
the backend), rollout to other repos (W7).

### 7.12 Build vs adopt (the maintainer's risk 1)

The risk is real, but it sits at the periphery, where mature tools already exist.

- **Adopt:** evals (Harbor/Inspect), agent cost and tokens (Claude Code OTel), dashboards (Grafana),
  boards and status (GitHub Projects), sandbox (native, then a dedicated sandbox tool).
- **Integrate:** policy as code (Rego/Cedar + Conftest), slice templates (spec-kit preset or OpenSpec),
  OTel export, the decision queue on GitHub.
- **Build:** only the thin glue that no mature tool covers.
- **Drop:** anything without a measured benefit. No eval result exists yet for the current harness; E3–E9
  produce the first one.

## 8. Waves (order of execution)

Dependencies first; each wave ends with a measurable change against §3.

| Wave | Slices | Why first | Exit check |
|---|---|---|---|
| **W0 — Repair and unblock** | U0, Q0, Q1, C1, O0 | Real vulnerabilities, a dead test tier, a logging bug and a missing connect timeout are debt every later gate would trip on | `cargo deny check advisories` clean except documented ignores; Extended Tests green; lib test step measured on CI |
| **W1 — Upstream, paved road, the decisions that shape the rest** | U1–U5, U7 (Epics + open TASKs), U8, C2, C3, Q2, Q3, Q6 (informative), Q9, Q10, Q11, S1; decide the release model (C4 design) and the agent identity (§7.0) | From here on the backlog lives in issues, and the rules every later slice runs under are fixed | findings and open backlog are issues in the Project; CodeRabbit reviews a PR; no admin bypass needed |
| **W2 — Evals foundation + harness baseline** | E1, E3, E3b, E4, E5 (authoring), E6, E8, E7 (2 adapters), Q4, Q5 (informative), K0, K1 (report mode), M0, M1, the SDD pilot M2–M3; then **one approved baseline run of the current harness** on ≥30 tasks | Premise 2: no harness change before the current harness has a number | 30 validated tasks; a baseline result file for the current harness |
| **W3a — First harness changes, each through the eval gate** | K6 (`AGENTS.md`), H1–H3, S2, S3, `kb check` in CI (part of K2), K3 (Starlight site on the new nodes), campaign files (part of E9) | Every change here is measured against the W2 baseline. Split from W3b by the maintainer on 2026-12-24, so that the first verdict comes sooner | first *better / worse / inconclusive* verdict; site live |
| **W3b — The specs leave the tree** | SDD retirement: M4, M5, the part of M6 that it needs, and M8; the rest of K2. SPEC-04 first | The migration alone is 22 pull requests, and its gate comes after those of W3a. M7, the rest of M6, and the drift and rotation runs of E9 have no date | specs retired from the tree |
| **W4 — Observability** | O1, O2; then O3, O4, B1 once O2 measured the backend's real cost | The system and the agents become visible | dashboards for BSP and for agent cost |
| **W5 — Autonomy, first rung** | U6, U9, E2, K7, first rung of §9 (dependency bumps), deferred items whose trigger fired | Needs W2–W4 | dependency bumps merge on green gates without the maintainer touching them |
| **W6 — Release** | C4 (build), C5, C6, C7 decision, SEC1–SEC3 | Professional release once the gates exist | signed release with SBOM and provenance |
| **W7 — Rollout** | apply the `.github` standard to the other repos (label/Project sync, PR-Agent on private repos) | Only after the pilot has numbers | each repo has its pillar table in `AGENTS.md` |

W0–W1 cost no model tokens beyond the agent sessions that implement them. W2's baseline run is the first
paid (or subscription) eval run and needs the maintainer's OK.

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

- **Tonight's planning:** 8 research subagents + 1 builder check + 1 critic, all on Sonnet (~1.7 M tokens
  in total), plus the planning session; local baseline ~15 min of CPU plus the mutation sample.
- **W0–W4:** no paid service. Actions minutes are free on a public repo. Model tokens only for the agent
  sessions that implement slices.
- **W2 onward:** eval runs are paid (or use the subscription) per campaign (`approved_by` per paid cell). A first pilot is needed before
  any monthly estimate.
- **SDD retirement (M2–M8):** reading the specs is ~280 k tokens once; with writing, the separate verifier
  and the M5 eval, expect a few million tokens on Sonnet in total. The pilot (M2) measures the real cost per
  cluster before the rollout is approved; the archive (~1.7 M tokens) is only searched for decisions, never
  read whole.
- **CodeRabbit:** free on public repos. PR-Agent (private repos) costs the tokens of the key it uses.

## 12. What only the maintainer can do or decide

1. U0: update `gh`, grant the `project` scope, check Settings → Planning and the GitHub plan.
2. Create the public `andrade-filipe/.github` repo (a local draft is ready).
3. Install the CodeRabbit app on Relativist (Q9).
4. Change the branch rules (Q10): it removes the admin bypass habit.
5. Approve paid eval cells (from the W2 baseline run on) and the user-level telemetry config (B1).
6. Decide crates.io publication (C7) — irreversible.
7. Decide where the private eval tasks live (decided on 2026-12-18: the private `evals` repo).
8. Decide the agent identity: a GitHub App or a machine account (§7.0).
9. Decide on bincode 2 (unmaintained, it is the wire format): accept with an expiry, or plan a migration.
10. Keep Docker Desktop running when evals run (Harbor's sandbox).
11. Review the SDD-migration pilot (M3): the node shapes and a sample of dropped requirements.
12. Approve this design; then each wave becomes a plan (`writing-plans`) and issues.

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

## Appendix A — The tools Relativist will use

Status: **adopt** (in the plan), **keep** (already in the repo, stays), **deferred** (with the trigger in
§7.11), **cut**. Layer: where it runs and whether it blocks (§7.10). Licenses come from the research notes and the tool catalog; re-check each one when it is adopted.

### Upstream and process
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| GitHub Issues (types, fields, sub-issues, dependencies) | every piece of work, with Definition of Ready | GitHub (free) | repo | W1 | adopt |
| GitHub Projects (user-level "All" + public "Relativist Roadmap") | one view of all projects, filters, insights | GitHub (free) | account | W1 | adopt |
| Issue forms + `intake` workflow (draft in `.github`) | assumptions register, runnable acceptance, blocks agents | own (thin glue) | PR/issue events | W1 | adopt |
| `gh` CLI ≥ 2.108 + GitHub MCP server (read-only by default) | agents read/write issues and the Project | MIT | agent sessions | W1/W5 | adopt |
| `label-sync`, `sync-project`, `digest` workflows | labels, Project membership, daily digest without LLM | own (thin glue) | `.github`, scheduled | W1/W5 | adopt |

### Benchmarks and evals
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| Harbor (pinned) | harness- and model-agnostic agent evals; adapters for Claude Code, OpenCode, Hermes, Codex, Goose, Aider, mini-swe-agent; custom agents | Apache-2.0 | laptop + Docker | W2 | adopt |
| Inspect AI + inspect_swe | plan B runner | MIT | laptop | — | fallback |
| mini-swe-agent | control arm (detects model/infra drift) | MIT | laptop | W2 | adopt |
| DuckDB | query eval results (ATIF, `result.json`) | MIT | laptop | W2 | adopt |
| Criterion or divan | real product benchmarks (replace the placeholder) | Apache-2.0/MIT | local + CI | W2 | adopt |
| gungraun (ex iai-callgrind) or CodSpeed (simulation) | noise-robust perf regression in CI (instruction counts) | MIT/Apache-2.0 · CodSpeed: free for OSS, unverified | CI, informative | W5 | adopt (pick one in E2) |
| Existing `src/bench/` suite + `reproduce_article/` | research benchmarks and frozen article evidence | Apache-2.0 | local | — | keep (frozen) |

### Observability
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| `tracing` + `tracing-subscriber` | structured logs and spans | MIT | product | W0/W4 | keep (fix filter) |
| `prometheus-client` | the 10 coordinator metrics on `/metrics` | Apache-2.0/MIT | product | W4 | keep (wire it) |
| OpenTelemetry SDK + `opentelemetry-otlp` + `tracing-opentelemetry` | distributed traces coordinator ↔ workers | Apache-2.0 | product, feature `otel` | W4 | adopt |
| `grafana/otel-lgtm` | one-container backend: traces, metrics, logs, profiles | Apache-2.0 (components AGPL) | laptop, compose profile `obs` | W4 | adopt |
| Claude Code OpenTelemetry export | agents' cost, tokens, tool failures | Anthropic | user-level env | W4 | adopt (B1) |
| Pyroscope | profiling on demand | Apache-2.0 / AGPL server | laptop | — | deferred |

### Code quality and review
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| rustfmt, clippy (`-D warnings` + `unwrap_used`, `expect_used`, `print_stdout`, `undocumented_unsafe_blocks`) | style and coding standards as law | MIT/Apache-2.0 | required | W0/W1 | keep + extend |
| cargo-nextest ≥ 0.9.150 | test runner, JUnit report (doctests stay on `cargo test --doc`) | MIT/Apache-2.0 | required | W1 | adopt |
| cargo-mutants | mutation: on the diff (informative), full core (weekly) | MIT | CI | W2 | adopt |
| cargo-llvm-cov | coverage delta → ratchet | MIT/Apache-2.0 | CI, informative first | W2 | adopt |
| semgrep CE (or Opengrep) + project rules | SAST; replaces the ad-hoc grep lints of SPEC-22 | LGPL-2.1 | required after triage | W1 | adopt |
| cargo-machete | unused dependencies | MIT/Apache-2.0 | informative | W1 | adopt |
| cargo-semver-checks | public API breaks | MIT/Apache-2.0 | required (if published) | — | deferred (after C7) |
| CodeRabbit | AI review on every PR (free on public repos) | proprietary | app, informative | W1 | adopt |
| PR-Agent | AI review on private repos, any model | MIT | — (not used in Relativist) | W7 | adopt elsewhere |
| proptest | property tests for invariants | MIT/Apache-2.0 | required (in tests) | — | keep |

### Security and supply chain
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| cargo-deny | licenses/bans/sources (required) + advisories (scheduled); replaces the `cargo audit` job | MIT/Apache-2.0 | CI | W1 | adopt |
| osv-scanner | second opinion on advisories (caught rustix, anyhow) | Apache-2.0 | scheduled | W1 | adopt |
| Dependabot | dependency PRs (grouped) | GitHub (free) | repo | — | keep (fix the stale PRs) |
| pinact | pin every Action by SHA | MIT | one-off + review | W1 | adopt |
| zizmor | audit workflows | MIT | required | W1 | adopt |
| actions/attest-build-provenance + cargo-cyclonedx | provenance and SBOM for releases | MIT/Apache-2.0 | release | W6 | adopt |
| Betterleaks | secrets scan (gitleaks successor) | MIT | pre-commit + CI | W6 | adopt |
| cargo-fuzz | fuzz the frame parser (reads untrusted bytes) | MIT/Apache-2.0 | scheduled | W6 | adopt |
| OpenSSF Scorecard | badge | Apache-2.0 | — | — | cut |

### CI/CD and release
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| GitHub Actions + reusable workflows from `andrade-filipe/.github` | the paved road, called by SHA | — | CI | W1 | adopt |
| `branch-policy.yml` (GitFlow-lite) | branch naming and targets | own | required | — | keep |
| release-plz (`pr_branch_prefix = "release/"`, `publish = false`) | version bump, CHANGELOG, tag | MIT/Apache-2.0 | `main` | W6 (spike) | adopt |
| dist (cargo-dist) | binaries and installers for Linux/macOS/Windows; replaces `release.yml` | MIT/Apache-2.0 | tag | W6 | adopt |
| Docker image on GHCR (`docker.yml`) | container distribution, non-root | — | tag | W6 | keep (harden) |
| crates.io | library publication | — | — | — | maintainer's decision (C7) |

### Knowledge Base
| Tool | What for | License | Layer / where | Wave | Status |
|---|---|---|---|---|---|
| Markdown + typed frontmatter (concept, contract, invariant, decision, guide) | the knowledge itself, replacing the SDD specs | — | repo | W2/W3 | adopt |
| graphify / tracey / duvet / Context7 | candidates to build the graph and requirement coverage before writing our own (K0) | various | — | W2 | evaluate (K0) |
| `kb build` / `kb check` | graph build and gate — only the parts no tool covers | own (thin) | CI, report → required | W2/W3 | adopt (after K0) |
| Starlight + `starlight-llms-txt` + `starlight-links-validator` + Pagefind | human-readable site, `llms.txt`, link check, search; GitHub Pages | MIT | CI + Pages | W3 | adopt |
| rustdoc (`-D warnings`) | API reference under `/api/` | MIT/Apache-2.0 | CI | W3 | adopt |
| MADR 4.0 | decision records | CC0/MIT | repo | W3 | adopt |
| `AGENTS.md` | short index for every harness; `CLAUDE.md` points at it | — | repo | W3 | adopt |
| `kb-mcp` | graph queries for agents over MCP | own | agent sessions | — | deferred (after K7) |
