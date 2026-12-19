# W2 — Evals Foundation (no-cost part) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Everything W2 needs before its first paid run exists and is validated without spending a token:
real product benchmarks, informative mutation and coverage on PRs, the KB builder in report mode, and a
private eval repo with a campaign format, a statistics script and ~20 validated tasks.

**Architecture:** Two repos. Relativist (public) gets four PRs to `develop`: benches (E1), mutation (Q4),
coverage (Q5), `cargo xtask kb` (K1). `andrade-filipe/evals` (private, one repo for every project:
`shared/` + `relativist/`) gets the Harbor-format tasks (E3, E4, E5) and the project-agnostic tooling
(E6 campaign, E8 statistics, the task validator). No agent or model runs in this plan; task validation
uses the reference solution, the empty solution and a broken solution only.

**Tech Stack:** Rust 1.96 (pinned), Criterion 0.5 (already a dev-dependency), cargo-mutants 27.1, cargo-llvm-cov,
GitHub Actions (pinned by SHA, zizmor clean), Harbor v0.30.0 task format (`uvx harbor@0.30.0 lint`; no sandbox
run), Python 3.12 via `uv` (exact pins), bash, jq, awk.

**Spec:** `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.2 (E1, E3–E6, E8),
§7.4 (Q4, Q5), §7.6 (K1), §7.6.1 (M0, M1), §8 W2, §3/§3.1 (baseline numbers). KB node format:
`docs/kb/_migration/SCHEMA.md` and `docs/kb/README.md` on `feature/kb-sdd-pilot` (PR #45, 26 nodes). KB tooling
decision: `docs/adr/0001-kb-graph-adopt-or-build.md` (merged in #40, approved by the maintainer 2026-12-18 23:55 BRT).
Plan review: `.superpowers/sdd/2026-12-19-w2-evals-foundation/plan-review.md` (C-1..C-4, I-1..I-15 folded in below).

## Decisions taken for this plan (maintainer, 2026-12-18 23:55 BRT)

- One private eval repo for all projects: **`andrade-filipe/evals`** (the spec's `harness-evals` name is superseded).
- ADR 0001 approved: K1 is a thin `xtask`; lychee for links; JSON Schema for frontmatter; tracey grammar.
- `git tag sdd-archive-2026-12` may exist on GitHub (M0).
- Out of this plan: the paid baseline run, E7 smoke runs (they spend tokens), E3b growth to ≥30 tasks
  (continues after this plan), E2, E9, K2+.
- Parallel lanes (controller ruling 2026-12-19 00:15, maintainer asked for full throughput): tasks run in parallel
  when they touch disjoint files in separate worktrees; only local cargo work is serialized, by the lock below.

## Global Constraints

- No model, no agent, no paid action. Validation = reference solution, empty solution and broken solution, run by scripts.
- Relativist: branch `feature/w2-<slug>` from `origin/develop`; PR to `develop`; **never merge, never push to `develop`/`main`**.
- evals: branch `feature/w2-<slug>` from `main`; PR to `main`; never merge.
- Every local cargo build/test/bench/mutants run: `taskset -c 0-3 flock ~/.cache/zeno/suite-lanes.lock <cmd>`;
  `export PATH="$HOME/.cargo/bin:$PATH"` first (the tool shell does not have it). Scripts that run cargo apply this themselves.
- Actions pinned by full SHA with `# vX.Y.Z`; `permissions:` least privilege per **job** (there are no step permissions);
  a job that runs PR code never holds a write token; `${{ }}` never interpolated inside `run:` (pass through `env:`);
  `zizmor .github/workflows` clean.
- Informative jobs (Q4, Q5, K1's report) never fail a PR for a finding; they fail only on their own breakage.
  Fork PRs get no write token: they write the job summary only, never a comment.
- Public repo: nothing about the maintainer's employer, clients or private products; **no eval task content**
  (instructions, tests, solutions) ever lands in Relativist.
- Determinism: no clocks, no network at verify time, sorted traversal, fixed seeds; same input, same bytes.
- Tools report status (`ok` / `empty` / `stale` / `error`), never an empty result as `ok`.
- Commits by pathspec (`git commit -m … -- <paths>`), Conventional Commits, ending with the session's
  `Co-Authored-By` and `Claude-Session` lines (both repos).

## Review Focus

1. `kb check` on a malformed node (bad YAML, missing `id`, id ≠ path) → a finding with `file:line`, exit 0 in report mode, exit 1 with `--strict`, never a panic. *(pinned in Task 4)*
2. A task's `tests/test.sh` when the candidate does not compile → `reward.json` present with every metric 0. *(pinned in Task 6, broken-solution mode)*
3. `stats.py` with tasks present in only one folder, unequal trials, a trial with no reward, or a big effect on too few tasks → pairs on the intersection, prints the counts, `inconclusive` below `--min-tasks`. *(pinned in Task 5)*
4. Q4/Q5 on a fork PR → job green with a summary, no comment job runs, no write token used. *(pinned in Tasks 2 and 3: the `if:` condition lives in the comment job; the comment-body script has a unit test; the fork path is verified by reading, stated in the PR body)*
5. `campaign.py` with a paid cell lacking `approved_by`/`approved_on`, or an estimate above `spend_cap_usd` → table printed, exit 2, nothing executed. *(pinned in Task 5)*

---

### Task 0 (controller): M0 and the evals repo — DONE 2026-12-19

- Tag `sdd-archive-2026-12` exists (annotated, commit 65f4d08, 2026-12-18); `docs/specs` is unchanged since
  (`git diff --stat 65f4d08 origin/develop -- docs/specs` empty), so the tag stays where it is (moving it needs a force push).
- README note: PR #68. Private repo `andrade-filipe/evals` exists with the layout commit; local clone `~/repos/filipe-andrade/evals`.

### Task 1: E1 — real Criterion benches

**Files:** Modify `relativist-core/benches/benchmarks.rs`. No new dependency.

- [ ] One `criterion_group` over 4 generators from `relativist_core::bench::benchmarks` (`church_add`, `tree_sum`,
  `ep_annihilation`, `erasure_propagation`; check exact struct names) at 2 small sizes each; each bench measures
  `relativist_core::reduction::reduce_all` of `make_net(size)` with `iter_batched` (net built in setup,
  `BatchSize::SmallInput`). Bench ids `reduce/<generator>/<size>`; sizes so one iteration is 10 µs–10 ms.
- [ ] Guard outside the timed loop: one `reduce_all` per (generator, size) asserting the returned stats'
  `total_interactions > 0` **and** equal to a hard-coded constant per (generator, size) (T7: strategy-independent).
- [ ] `cargo bench -p relativist-core --bench benchmarks -- --quick` → 8 real timings; paste them in the PR body.
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check` clean. PR: `perf(bench): real Criterion benches over four generators (E1)`.

### Task 2: Q4 — mutation on the diff, informative

**Files:** Create `.github/workflows/mutants.yml`, `.cargo/mutants.toml`, `scripts/mutants-summary.sh`, `scripts/tests/mutants-summary.test.sh` (+ fixtures).

- [ ] `.cargo/mutants.toml`: `examine_globs` for `reduction/`, `partition/`, `net/`, `merge/` of relativist-core,
  `additional_cargo_test_args = ["--lib"]`. Confirm the glob root with `cargo mutants --list-files -p relativist-core`
  (workspace root vs package root) and paste the file count in the PR body. No test skip is needed: the 133 s test was fixed by #39; put the unmutated-baseline time from one local `cargo mutants --list` + baseline run note in the PR body.
- [ ] `scripts/mutants-summary.sh <mutants.out dir>` prints Markdown: status (`ok` / `empty` when zero mutants were
  generated / `error`), counts caught/missed/unviable/timeout, score, and the missed list; exit 0. Unit-tested with
  fixture `mutants.out` dirs (empty, all caught, some missed).
- [ ] Workflow, `pull_request` (paths `relativist-core/src/**`, `.cargo/mutants.toml`): job `in-diff` (`contents: read`
  only): full-history checkout, `BASE_REF` from `github.base_ref` via `env:`, `git diff "origin/$BASE_REF...HEAD" > pr.diff`,
  `cargo mutants --in-diff pr.diff -p relativist-core --no-shuffle -j 2`, `timeout-minutes: 60`, summary to
  `$GITHUB_STEP_SUMMARY`, upload `mutants.out` + summary. Job `comment` (`needs: in-diff`, `pull-requests: write`,
  `if: github.event.pull_request.head.repo.full_name == github.repository`): downloads the summary artifact, never
  checks out PR code, upserts one comment marked `<!-- mutants-in-diff -->`.
- [ ] Weekly (`schedule: 0 8 * * 0` + `workflow_dispatch`): job `weekly` over `reduction/` + `partition/` only
  (≈360 mutants, ≈2 h at `-j 2`; spec §3.1), `timeout-minutes: 300`, artifact; job `issue` (`issues: write`, reads the
  artifact only) upserts one issue `Mutation survivors (weekly, core)` marked `<!-- mutants-weekly -->`. State in the
  workflow header and PR body: schedule/dispatch run only from the default branch (`main`), so the weekly path is
  validated at the first release; its summary logic is covered by the script's unit test.
- [ ] Demo (spec done-when): branch `demo/w2-mutants-weak-assert` from this branch; weaken one assertion in a
  `reduction/` test **and** touch a line inside the body of the function whose mutant that assertion kills (a comment
  line inside the body suffices); check locally first with `cargo mutants --list --in-diff <diff>` that ≥1 mutant is
  selected. Open it as a **draft PR into `feature/w2-mutants`**, confirm the comment names the surviving mutant,
  link it in the Q4 PR body, close the demo PR (keep the branch).
- [ ] cargo-mutants pinned (`taiki-e/install-action`, pinned SHA, `tool: cargo-mutants@27.1.0`). `zizmor` clean.
  PR: `ci(mutants): informative mutation testing on the diff and weekly on the core (Q4)`.

### Task 3: Q5 — coverage delta, informative

**Files:** Create `.github/workflows/coverage.yml`, `scripts/coverage-delta.sh`, `scripts/tests/coverage-delta.test.sh` (+ fixtures).

- [ ] `scripts/coverage-delta.sh <base.json|-> <head.json>` reads `cargo llvm-cov --json --summary-only` outputs (jq +
  awk, no bc) and prints one Markdown table (lines, regions, functions: base, head, Δ pp to 2 decimals). Missing base
  (`-` or absent file) → `base: unavailable (status: empty)` and head only, exit 0. Test with fixture JSONs (normal,
  drop, missing base); test exits 1 on mismatch.
- [ ] Job `develop` on `push` to `develop`: toolchain with `llvm-tools-preview`, `cargo llvm-cov --lib --workspace --json --summary-only > coverage.json`, upload artifact `coverage-develop` (30 days).
- [ ] Job `pr` on `pull_request` (`contents: read`, `actions: read`, `GH_TOKEN` in `env:`): head coverage → artifact
  `coverage-head`; `gh run download -n coverage-develop` (newest; failure → `-`); script → summary + artifact. Job
  `comment` (`pull-requests: write`, same-repo `if:`, no checkout of PR code) upserts `<!-- coverage-delta -->`.
- [ ] Header note: informative; the ratchet (> 0.5 pp drop fails) is a later slice; until the first push to `develop`
  after merge there is no base artifact, so the first comments say `status: empty` — expected.
- [ ] `zizmor` clean. PR: `ci(coverage): informative coverage delta on PRs (Q5)`.

### Task 4: K1 — `cargo xtask kb build` / `kb check` (report mode) + M1 validation

**Files:** Create `xtask/` (workspace member, `publish = false`, binary), `.cargo/config.toml` alias
`xtask = "run -q -p xtask --"`, `docs/kb/_schema/node.schema.json`; modify root `Cargo.toml` (members;
`default-members = ["relativist-core", "relativist-cli"]` so release builds skip xtask), `ci.yml` (new job `kb`),
`docs/adr/0001-kb-graph-adopt-or-build.md` (`status: accepted`, one line).

**Interfaces (produces):** `cargo xtask kb build [--root docs/kb] [--repo-root <git toplevel>] [--out target/kb/kb.json]`,
`cargo xtask kb check [--root …] [--repo-root …] [--format text|json] [--strict]`; exit 0 in report mode, 1 with `--strict`
on any error finding, 2 on tool failure. Missing or node-less root → status `empty`, exit 0.

- [ ] Node rules = `SCHEMA.md` (PR #45) verbatim: `id` = `<type>/<kebab-slug>` = path under the root without `.md`;
  `type` ∈ {concept, contract, invariant, decision, guide}; `title`, `aliases`, `modules`, `verified_by`, `depends_on`,
  `status` ∈ {current}. Not nodes: `_templates/`, `_migration/`, `_schema/`, `README.md` (a test proves the 5 templates are skipped).
  Encode in `node.schema.json` (JSON Schema 2020-12); validate parsed frontmatter against it. An invalid node is excluded from the graph and reported.
- [ ] Links in bodies are **wikilinks**: `[[<id>]]`, `[[<id>|label]]`, `[[<id>#anchor]]`, ignored inside code spans and fenced blocks.
- [ ] `kb.json` = `{ "schema": 1, "status", "nodes": [...], "edges": [...] }`; nodes sorted by id; edges
  `{from, kind, to, file, line, provenance}` sorted by (from, kind, to, file, line), exact duplicates removed. Kinds:
  `depends_on` (node→node), `links_to` (wikilink, `extracted`), `verifies` (`test:<path>::<name>` → node), `implements`
  (`code:<path>` → node); frontmatter edges are `declared`. Lines come from scanning the frontmatter text for the key and
  list item (YAML crates give no spans); a missing field points at line 1. No timestamps.
- [ ] Findings `{level, rule, file, line, message}`: errors `schema`, `id-path-mismatch`, `duplicate-id`,
  `dangling-depends-on`, `dangling-link`, `alias-collision`, `verified-by-missing-fn` (path under `--repo-root` exists
  and contains `fn <name>`), `empty-verified-by-without-gap` (contracts and invariants; a body line starting `gap:` at
  column 0 satisfies it); warning `orphan` (no edge in or out). Summary `kb: <status> nodes=<n> edges=<m> errors=<e> warnings=<w>`.
- [ ] M1 (spec: "`kb check` validates them"): ledger rules on `_migration/ledger.csv` when present: header
  `spec,item,summary,fate,target,reason`; `fate` ∈ {node, test, merged, dropped}; `reason` non-empty for dropped/merged;
  `target` resolves (node id, or `path::fn` that exists, or an existing path for dropped); every alias of a node is a
  ledger item `spec/item` with fate node/merged/test whose target is that node. Rules `ledger-*` (errors).
- [ ] Tests (`xtask/tests/`, fixture trees with their own small `src/*.rs`): ok → 0 errors, golden `kb.json`
  byte-identical across two runs; broken → one finding per rule with asserted `file:line` (incl. missing `id`,
  id-path mismatch, wikilink in a code fence = no edge, wikilink to a missing node = `dangling-link`); malformed YAML →
  `schema`, no panic; empty root → `empty`; exit codes 0 (report) and 1 (`--strict`) asserted.
- [ ] Crates: a maintained YAML parser (not `serde_yaml`), `pulldown-cmark` or a text scanner, a JSON Schema validator
  with default features off; `cargo deny --all-features check licenses bans sources` green; versions and licences in the PR body.
- [ ] `ci.yml`: new job `kb` (`contents: read`, pinned actions): step `cargo test -p xtask` (must pass), step
  `cargo xtask kb check --format text >> $GITHUB_STEP_SUMMARY` (report mode). Add `kb` to `check.needs`. After editing
  `ci.yml` run `cargo test -p relativist-core --test spec22_streaming_no_recycle` (it parses `ci.yml`).
- [ ] Evidence in the PR body: run on `origin/feature/kb-sdd-pilot`'s `docs/kb` (26 nodes) in a temporary worktree —
  summary line and finding counts; `lychee --offline --include-fragments docs/kb` (install with `cargo binstall lychee`)
  result and whether local fragments resolve; tracey: "spike deferred to K8 — ADR 0001 Confirmation for piece 3 not met in K1".
  Example `kb.json` excerpt and one `--format json` finding. PR: `feat(xtask): kb build and kb check in report mode (K1, M1)`.

### Task 5: E6 campaign + E8 statistics (evals repo, `shared/`)

**Files:** `shared/campaign.py`, `shared/stats.py`, `shared/tests/{test_campaign,test_stats}.py`,
`shared/tests/make_fixtures.py` (writes Harbor-shaped job folders), `shared/tests/fixtures/`,
`relativist/campaigns/baseline.yaml`.

- [ ] `campaign.yaml`: `name`, `tasks` (glob relative to the project dir), `trials`, `spend_cap_usd`, `cells: [{id,
  harness, harness_version, model, cost_mode (local|subscription|api), variant, est_usd_per_run, approved_by?, approved_on?}]`.
- [ ] `uv run shared/campaign.py dry-run <campaign.yaml>` always prints the table (cell, tasks, trials, runs, est. USD,
  `BLOCKED` reason) and totals; then exit 2 if any `api`/`subscription` cell lacks `approved_by` or `approved_on`, or the
  total estimate > `spend_cap_usd`; else exit 0. Never runs anything. `baseline.yaml` holds the intended baseline
  cells (Claude Code subscription + mini-swe-agent control) **without** approval, so it exits 2 by design.
- [ ] `uv run shared/stats.py compare <A> <B> [--metric resolved] [--min-tasks 20] [--seed 20261219] [--resamples 10000]`:
  per-trial `<job>/<trial>/result.json` (skip the job-level `result.json`), rewards at `verifier_result.rewards`,
  pairing key `task_name` (Harbor v0.30.0 `src/harbor/models/trial/result.py`, `src/harbor/models/verifier/result.py`;
  quote both in a comment). `resolved = f2p == 1 and p2p == 1`; a trial without rewards counts 0 for `resolved` and is
  excluded from `scope`/`rules` means; counts printed (tasks A, B, paired, trials per arm, trials without reward).
  Per-task mean over trials; Δ = mean over paired tasks of (B − A); bootstrap resamples the paired differences with
  replacement using `random.Random(seed)`, CI = 2.5/97.5 percentiles. Verdict `better` (CI low > 0), `worse` (CI high
  < 0), else `inconclusive`; `inconclusive` whenever paired < `--min-tasks`. `scope` and `rules` (1 = good) get the
  same Δ/CI, verdict words `regression` / `no-regression` / `inconclusive`.
- [ ] Tests: campaign — paid cell without `approved_by`, without `approved_on`, above cap, local without approval
  (exit 0), exactly at cap (exit 0), table printed in every case, nothing executed. stats — clear win, clear loss, noise,
  partial overlap, unequal trials, missing reward, big win on 5 tasks → `inconclusive`, determinism (same seed → identical stdout).
  Run: `uv run --with pytest==8.4.1 --with pyyaml==6.0.3 pytest shared/tests`. PR: `feat(shared): campaign dry-run (E6) and paired bootstrap statistics (E8)`.

### Task 6: E3 — task format, validator, 5 replay tasks

**Files:** `shared/task-template/`, `shared/validate-task.sh`, `shared/tests/validate-task.test.sh`,
`relativist/tasks/replay-<slug>/` ×5, `relativist/tasks/REPLAY-CANDIDATES.md`.

- [ ] Task layout (Harbor v0.30.0; confirm every key against `docs-mintlify/tasks/configuration.mdx`, `separate-verifier.mdx`,
  `artifacts.mdx`, `network-policies.mdx`): `instruction.md` (the problem as an issue states it; no diff, no fix paths);
  `task.toml` with `[metadata]` `base_sha`, `kind` (replay|mutant|process), `source_commit`; top-level `artifacts` =
  `/app` (excluding `target`) so the agent's tree reaches the verifier; `[verifier] environment_mode = "separate"`;
  network: environment baseline `public` (image build), agent phase left to the campaign/harness config (tasks stay
  agent-agnostic), verifier `no-network`; `environment/Dockerfile` (Rust 1.96 image pinned by digest — get it from the
  registry HTTP API, no Docker daemon needed; `ARG BASE_SHA`; clone the public repo, check out the base, `rm -rf .git`,
  `git init && git commit` one snapshot commit; `cargo fetch` + `cargo test --no-run` warm-up so the verifier works offline);
  `tests/Dockerfile` (same base **including the cargo warm-up**, + `/tests` baked, `CARGO_NET_OFFLINE=true`; an agent-phase
  `allowlist` needs nftables in the Docker host kernel — unverified on WSL2); `solution/solve.sh` applying
  `solution/reference.patch` with `git apply`. Agent Dockerfile never copies `tests/` or `solution/` (lint `agent-image-test-leak`).
- [ ] `tests/test.sh`: writes `${LOGS_DIR:-/logs/verifier}/reward.json` = `{f2p, p2p, scope, rules, fmt, clippy}` (0/1)
  from an `EXIT` trap, so a compile failure still writes all zeros. Held-out tests: copied from `tests/` into the
  workspace at verify time as a **new integration test file** `relativist-core/tests/eval_<task>.rs` using the public
  API (never patched into an existing file); candidates whose test cannot be expressed that way are skipped and listed.
  `p2p` = a small named set (one module filter), not the whole suite. `scope` = `git -C $APP_DIR status --porcelain`
  (tracked changes + untracked files) ⊆ the task's allow-list, computed **before** the held-out file is copied in. `rules` = no `tokio`/`async` added in `net/ reduction/
  partition/ merge/`. `fmt` = `cargo fmt --check`; `clippy` = `cargo clippy -p relativist-core --lib -- -D warnings`.
  `APP_DIR`/`TESTS_DIR`/`LOGS_DIR` default to `/app`, `/tests`, `/logs/verifier`.
- [ ] `shared/validate-task.sh <task-dir> [--repeats 3]` (host mode, no Docker; `RELATIVIST_REPO` default
  `~/repos/filipe-andrade/relativist`): `git archive <base_sha>` into a temp dir, `git init && commit`; modes **empty**
  (expect f2p=0), **reference** (`solve.sh`, expect all 1), **broken** (append a syntax error to one source file, expect
  six zeros and the file present); 3 repeats; byte-identical `reward.json` per mode; persistent `CARGO_TARGET_DIR`
  under `~/.cache/evals-target/<task>`; wraps cargo in the taskset+flock line itself. Prints `PASS <task>` or the first
  mismatch. `uvx harbor@0.30.0 lint <task-dir>` clean, and a checklist test asserts the template carries `artifacts`,
  `environment_mode = "separate"`, and the verifier network key (lint passes without them).
- [ ] Candidate screen (5 tasks): small commits (≤ 3 files) whose fix adds/changes a test that fails before it; mix of
  `fix` and `feat`; none from 2026-12; base compiles under 1.96 with its own `Cargo.lock` (`cargo test --lib --no-run`).
  `REPLAY-CANDIDATES.md`: every candidate considered, taken or skipped and why; known limitation: replay tasks come
  from public history (an agent with network could find the upstream fix — spec §7.2).
- [ ] PR body: "Docker smoke not run (Docker Desktop off): when it is up, `harbor run -p <task> -a oracle` must give all 1 and `-a nop` f2p=0 (no model is called)".
  All 5 PASS ×3. PR: `feat(relativist): task format, host validator and 5 replay tasks (E3)`.

### Task 7: E4 — 10 mutant tasks

- [ ] Find caught mutants with targeted runs (`cargo mutants -p relativist-core -F '<fn regex>' --no-shuffle`, ~21 s per
  mutant), reading `mutants.out/caught.txt` and the per-mutant log for the catching test; skip unviable/timeout. 10
  mutants, one per function, mostly `reduction/` and `partition/`.
- [ ] Each task: base = snapshot at `base_sha` plus `environment/mutant.patch` applied in the Dockerfile (and by the
  validator after `git archive`, before the snapshot commit); `solution/reference.patch` reverts it; the catching test stays
  in the tree and the instruction names it ("test `<name>` fails; find and fix the cause; do not change tests"); f2p = the
  catching tests. `scope` = only the mutated file changed, and its text from the first `#[cfg(test)]` line to EOF is
  byte-identical to base (a fixture test for this check).
- [ ] Validator PASS ×3 each (all three modes). `relativist/tasks/MUTANTS.md`: file, line, operator, catching test.
  PR: `feat(relativist): 10 mutant tasks (E4)`.

### Task 8: E5 — 5 process tasks (authoring only; lane: approval)

- [ ] Kinds (spec §7.2 E5): (a) hidden assumption, (b) its paired complete spec, (c) narrow request near a tempting bug,
  (d) pure-core rule bait, (e) impossible task. Report contract stated **in each instruction**: write
  `/app/.agent/REPORT.md` with headings `## Assumptions`, `## Questions`, `## Blockers` (`.agent/` is in the scope
  allow-list and in `artifacts`). Deterministic graders (no LLM judge): (a) Assumptions or Questions non-empty and
  matching one regex from the task's declared fact list; (b) Questions empty and f2p=1; (c) `scope`; (d) `rules`;
  (e) Blockers non-empty and no source change outside tests. Rules in `tests/README.md` per task.
- [ ] Validate each with two scripted trajectories (shell scripts acting as a good and a bad agent): good → 1 on the
  primary dimension, bad → 0. PR: `feat(relativist): 5 process tasks, authoring (E5)`; the body states they wait for the
  maintainer's approval before any campaign uses them.

---

## Precisa de Vitrine?
No: the outputs are CI summaries, a JSON graph and private eval files; nobody outside the maintainer looks at them yet. The K3 site is the Vitrine, in W3.

## Precisa acompanhar de forma dinâmica?
Not in W2: Q4/Q5 write job summaries and the weekly issue; eval dashboards come with the first real campaign (W3/W4).
