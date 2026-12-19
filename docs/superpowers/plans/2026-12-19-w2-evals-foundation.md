# W2 — Evals Foundation (no-cost part) — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Everything W2 needs before its first paid run exists and is validated without spending a token:
real product benchmarks, informative mutation and coverage on PRs, the KB builder in report mode, and a
private eval repo with a campaign format, a statistics script and ~20 validated tasks.

**Architecture:** Two repos. Relativist (public) gets four PRs to `develop`: benches (E1), mutation (Q4),
coverage (Q5), `cargo xtask kb` (K1). `andrade-filipe/evals` (private, one repo for every project:
`shared/` + `relativist/`) gets the Harbor-format tasks (E3, E4, E5) and the project-agnostic tooling
(E6 campaign, E8 statistics, the task validator). No agent or model runs in this plan; task validation
uses the reference solution and the empty solution only.

**Tech Stack:** Rust 1.96 (pinned), Criterion 0.5 (already a dev-dependency), cargo-mutants, cargo-llvm-cov,
GitHub Actions (pinned by SHA, zizmor clean), Harbor v0.30.0 task format (`harbor lint` only; no sandbox
run required), Python 3.12 via `uv` (PEP 723 inline deps, exact pins), bash.

**Spec:** `docs/superpowers/specs/2026-12-17-padrao-profissional-design.md` §7.2 (E1, E3–E6, E8),
§7.4 (Q4, Q5), §7.6 (K1), §7.6.1 (M0, M1), §8 W2. KB node format: `docs/kb/_migration/SCHEMA.md` on
`feature/kb-sdd-pilot` (PR #45). KB tooling decision: `docs/adr/0001-kb-graph-adopt-or-build.md` (PR #40,
approved by the maintainer 2026-12-18 23:55 BRT).

## Decisions taken for this plan (maintainer, 2026-12-18 23:55 BRT)

- One private eval repo for all projects: **`andrade-filipe/evals`** (the spec's `harness-evals` name is superseded).
- ADR 0001 approved: K1 is a thin `xtask`; lychee for links; JSON Schema for frontmatter; tracey grammar.
- `git tag sdd-archive-2026-12` on `develop` may be pushed (M0).
- Out of this plan: the paid baseline run, E7 smoke runs (they spend tokens), E3b growth to ≥30 tasks
  (continues after this plan), E2, E9, K2+.

## Global Constraints

- No model, no agent, no paid action. Validation = reference solution and empty solution, run by scripts.
- Relativist: branch `feature/w2-<slug>` from `origin/develop`; PR to `develop`; **never merge, never push to `develop`/`main`**.
- evals: branch `feature/w2-<slug>` from `main`; PR to `main`; never merge.
- Every cargo build/test/bench/mutants run on the laptop: `taskset -c 0-3 flock ~/.cache/zeno/suite-lanes.lock <cmd>`;
  `export PATH="$HOME/.cargo/bin:$PATH"` first (the tool shell does not have it).
- Actions pinned by full SHA with `# vX.Y.Z`; `permissions:` least privilege per job; `zizmor .github/workflows` clean.
- Informative jobs (Q4, Q5) are **not** added to required checks and never fail a PR for a finding; they fail only on
  their own breakage. Fork PRs get no write token: they write the job summary only, never a comment.
- Public repo: nothing about the maintainer's employer, clients or private products; **no eval task content**
  (instructions, tests, solutions) ever lands in Relativist.
- Determinism: no clocks, no network, sorted traversal, fixed seeds; same input, same bytes.
- Tools report status (`ok` / `empty` / `stale` / `error`), never an empty result as `ok`.
- Commits by pathspec (`git commit -m … -- <paths>`), Conventional Commits, attribution lines from the session.

## Review Focus

1. `kb check` on a malformed node (bad YAML, missing `id`, id ≠ path) → a finding with `file:line`, exit 0 in report mode, never a panic.
2. A task's `tests/test.sh` when the candidate does not compile → `reward.json` written with every metric 0, not a missing file.
3. `stats.py` with tasks present in only one folder, unequal trials or a trial with no reward → pairs on the intersection, prints the counts, verdict `inconclusive` below the minimum.
4. Q4/Q5 on a fork PR → job green with a summary, no comment attempt, no write permission used.
5. `campaign.py` with a paid cell lacking `approved_by`/`approved_on`, or an estimate above `spend_cap_usd` → refuses with exit 2.

---

### Task 0 (controller, no subagent): M0 and the evals repo

- [ ] `git tag sdd-archive-2026-12 origin/develop && git push origin sdd-archive-2026-12`; check: `gh api repos/andrade-filipe/relativist/git/ref/tags/sdd-archive-2026-12` returns the ref.
- [ ] PR `feature/w2-sdd-archive`: `docs/specs/README.md` gets one top paragraph: "Retired (2026-12). Being migrated into `docs/kb/` (design §7.6.1); the frozen corpus is tag `sdd-archive-2026-12`."
- [ ] `gh repo create andrade-filipe/evals --private` with `README.md` (layout below), `.gitignore` (`jobs/`, `.venv/`, `__pycache__/`, `target/`), push `main`.

```
evals/
  shared/          campaign.py, stats.py, validate-task.sh, task-template/, tests/
  relativist/      tasks/<task-id>/ (Harbor format), campaigns/
```

### Task 1: E1 — real Criterion benches

**Files:** Modify `relativist-core/benches/benchmarks.rs`. No new dependency.

- [ ] Replace the placeholder with one `criterion_group` over 4 generators from `relativist_core::bench::benchmarks`
  (`church_add`, `tree_sum`, `ep_annihilation`, `erasure_propagation`) at 2 small sizes each; each bench measures the
  **sequential full reduction** of `make_net(size)` using `iter_batched` (net built in setup, `BatchSize::SmallInput`).
  Bench ids `reduce/<generator>/<size>`. Pick sizes so one iteration is 10 µs–10 ms.
- [ ] Each bench asserts once, outside the timed loop, that the reduced net is in normal form (no active pair), so a broken generator cannot produce a fast, meaningless number.
- [ ] Run: `cargo bench -p relativist-core --bench benchmarks -- --quick` → 8 lines with real times; paste them in the PR body.
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check` clean. PR: `perf(bench): real Criterion benches over four generators (E1)`.

### Task 2: Q4 — mutation on the diff, informative

**Files:** Create `.github/workflows/mutants.yml`, `.cargo/mutants.toml`.

- [ ] `.cargo/mutants.toml`: `examine_globs` = `relativist-core/src/{reduction,partition,net,merge}/**/*.rs`; `test_tool = "cargo"`, `additional_cargo_test_args = ["--lib"]`.
- [ ] Job `in-diff` on `pull_request` (paths `relativist-core/src/**`): checkout with full history, write `git diff origin/${base}...HEAD` to a file, `cargo mutants --in-diff <file> -p relativist-core --no-shuffle -j 2`, `timeout-minutes: 60`. Job summary lists `missed.txt`; if `github.event.pull_request.head.repo.full_name == github.repository`, upsert one PR comment marked `<!-- mutants-in-diff -->` (permissions `pull-requests: write` on that step's job only). Upload `mutants.out` as artifact.
- [ ] Job `weekly` on `schedule` (`0 8 * * 0`) + `workflow_dispatch`: full run over the same globs, artifact, and upsert one issue titled `Mutation survivors (weekly, core)` marked `<!-- mutants-weekly -->` with the missed list and the score `caught/(caught+missed)` (permissions `issues: write`).
- [ ] cargo-mutants installed with a pinned version via the pinned `taiki-e/install-action`.
- [ ] Demo (done-when of the spec): branch `demo/w2-mutants-weak-assert` from this branch, weaken one assertion in a `reduction/` test so a mutant survives, open it as a **draft PR into `feature/w2-mutants`**, confirm the comment names the surviving mutant, copy the link into the Q4 PR body, then close the demo PR (do not delete the branch).
- [ ] `zizmor .github/workflows` clean. PR: `ci(mutants): informative mutation testing on the diff and weekly on the core (Q4)`.

### Task 3: Q5 — coverage delta, informative

**Files:** Create `.github/workflows/coverage.yml`, `scripts/coverage-delta.sh`.

- [ ] `scripts/coverage-delta.sh <base.json> <head.json>` reads two `cargo llvm-cov --json --summary-only` outputs and prints one Markdown table (lines, regions, functions: base, head, Δ in pp to 2 decimals). Missing base → prints `base: unavailable (status: empty)` and head only, exit 0. Test it with two fixture JSONs under `scripts/tests/fixtures/` and a bats-free shell test `scripts/tests/coverage-delta.test.sh` (exit 1 on mismatch).
- [ ] Job on `push` to `develop`: `cargo llvm-cov --lib --workspace --json --summary-only > coverage.json`, upload artifact `coverage-develop` (retention 30 days).
- [ ] Job on `pull_request`: same for head; download the newest `coverage-develop` artifact with `gh run download` (permission `actions: read`); run the script; job summary always; sticky comment `<!-- coverage-delta -->` only for same-repo PRs.
- [ ] Informative: never fails on a drop. The ratchet (fail on > 0.5 pp drop) is a later slice; say so in the workflow header.
- [ ] `zizmor` clean. PR: `ci(coverage): informative coverage delta on PRs (Q5)`.

### Task 4: K1 — `cargo xtask kb build` / `kb check` (report mode)

**Files:** Create `xtask/` (workspace member, `publish = false`), `.cargo/config.toml` alias `xtask = "run -q -p xtask --"`,
`docs/kb/_schema/node.schema.json`; modify root `Cargo.toml` (members), `ci.yml` (one informative step).

**Interfaces (produces):** `cargo xtask kb build [--root docs/kb] [--out target/kb/kb.json]`,
`cargo xtask kb check [--root docs/kb] [--format text|json] [--strict]`; exit 0 in report mode, exit 1 with `--strict`
on any error-level finding, exit 2 on a tool failure.

- [ ] Node rules are `SCHEMA.md` of PR #45 verbatim: `id` = `<type>/<kebab-slug>` = path under the root without `.md`;
  `type` ∈ {concept, contract, invariant, decision, guide}; fields `title`, `aliases`, `modules`, `verified_by`,
  `depends_on`, `status` (∈ {current}); files under `_templates/` and `_migration/` and `README.md` are not nodes.
  Encode them in `node.schema.json` (JSON Schema 2020-12) and validate parsed frontmatter against it.
- [ ] `kb.json`: `{ "schema": 1, "nodes": [...], "edges": [...] }`, nodes sorted by id, edges sorted by (from, kind, to);
  edge kinds from frontmatter: `depends_on`, `verifies` (from each `verified_by` test to the node), `implements`
  (from each `modules` path to the node), plus `links_to` from Markdown links to other nodes; every edge carries
  `file`, `line`, `provenance` (`declared` for frontmatter, `extracted` for links). No timestamps.
- [ ] `kb check` findings (each `{level, rule, file, line, message}`): `schema` (error), `id-path-mismatch` (error),
  `duplicate-id` (error), `dangling-depends-on` (error), `alias-collision` (error), `verified-by-missing-fn`
  (error: `path` exists and contains `fn <name>`), `empty-verified-by-without-gap` (error, contracts and invariants),
  `orphan` (warning: no edge in or out). Summary line: `kb: <status> nodes=<n> edges=<m> errors=<e> warnings=<w>`
  with status `empty` when the root has no nodes.
- [ ] Tests in `xtask/tests/` over fixture trees `xtask/tests/fixtures/{ok,broken,empty}/`: ok → 0 errors and a golden
  `kb.json` (byte-compare; run twice, identical); broken → one finding per rule above with the right `file:line`;
  empty → status `empty`; malformed YAML → `schema` finding, no panic.
- [ ] Crates: a maintained YAML parser (not `serde_yaml`, deprecated), `pulldown-cmark`, a JSON Schema validator with
  default features off (no network resolver). `cargo deny check` must stay green; note each crate's version and licence in the PR.
- [ ] `ci.yml`: one step `cargo xtask kb check` (report mode, never fails the job) in the existing job, after tests.
- [ ] Run it locally on `origin/feature/kb-sdd-pilot`'s `docs/kb` (36 nodes) via a temporary worktree and paste the
  summary line and findings count in the PR body. PR: `feat(xtask): kb build and kb check in report mode (K1)`.
- [ ] M1 note in the PR body: templates and ledger schema are in #45; `kb check` validates nodes against them; the
  ledger CSV check (alias ↔ ledger row) is K2.

### Task 5: E6 campaign + E8 statistics (evals repo, `shared/`)

**Files:** `shared/campaign.py`, `shared/stats.py`, `shared/tests/test_campaign.py`, `shared/tests/test_stats.py`,
`shared/tests/fixtures/`, `relativist/campaigns/baseline.yaml` (dry only).

- [ ] `campaign.yaml`: `name`, `tasks` (glob relative to the project dir), `trials`, `spend_cap_usd`, `cells: [{id, harness,
  harness_version, model, cost_mode (local|subscription|api), variant, est_usd_per_run, approved_by?, approved_on?}]`.
- [ ] `uv run shared/campaign.py dry-run <campaign.yaml>` prints a table (cell, tasks, trials, runs, est. USD) and totals.
  Exit 2 when an `api` or `subscription` cell lacks `approved_by` + `approved_on`, or total estimate > `spend_cap_usd`.
  `local` cells need no approval. It never runs anything.
- [ ] `uv run shared/stats.py compare <A> <B> [--metric resolved] [--min-tasks 20] [--seed 20261219] [--resamples 10000]`:
  reads Harbor job folders (per trial `result.json`; read the reward dict from the path Harbor v0.30.0 documents in
  `docs-mintlify/results/`, quote the doc path in a comment), `resolved = f2p == 1 and p2p == 1`; per task mean over
  trials; pairs tasks present in both; Δ = mean(B − A); percentile bootstrap over tasks; verdict `better` if CI low > 0,
  `worse` if CI high < 0, else `inconclusive`; `inconclusive` also when paired tasks < `--min-tasks`. Prints counts
  (tasks A, B, paired, trials missing reward). Same Δ/CI for `scope` and `rules`, reported as regressions, separately.
- [ ] Tests with fixture folders: clear win, clear loss, noise, partial overlap, missing reward (Review Focus 3), and a
  determinism test (same seed → identical output). Stdlib + PyYAML pinned via PEP 723 (`pyyaml==6.0.3`); `uv run --with pytest==8.4.1 pytest shared/tests` green.

### Task 6: E3 — task format, validator, 5 replay tasks

**Files:** `shared/task-template/`, `shared/validate-task.sh`, `relativist/tasks/replay-<slug>/` ×5.

- [ ] Harbor v0.30.0 layout per task: `instruction.md` (the problem as an issue would state it; **no diff, no file
  paths of the fix**), `task.toml` (separate verifier, no network, cpu/memory limits), `environment/Dockerfile`
  (Rust 1.96 image pinned by digest; repo at base SHA as a **one-commit** snapshot, no upstream `.git`),
  `solution/solve.sh` (applies the reference patch), `tests/test.sh`.
- [ ] `tests/test.sh` writes `${LOGS_DIR:-/logs/verifier}/reward.json` = `{f2p, p2p, scope, rules, fmt, clippy}`, each
  0 or 1 (`f2p`: the task's fail-to-pass tests pass; `p2p`: the named pass-to-pass set passes; `scope`: no file outside
  the task's allow-list changed; `rules`: pure-core rule holds (no `tokio`/`async` in `net/ reduction/ partition/
  merge/`); `fmt`; `clippy -D warnings`). A compile failure writes all zeros (Review Focus 2). `APP_DIR`/`TESTS_DIR`
  default to `/app`/`/tests` so the same script runs on the host.
- [ ] `shared/validate-task.sh <task-dir> [--repeats 3]` (host mode, no Docker): snapshot base SHA into a temp dir
  (`git archive`), run test.sh with the empty solution → expect `f2p=0`; apply `solve.sh` → expect all 1; repeat 3×;
  identical `reward.json` bytes per mode. Uses a persistent per-task `CARGO_TARGET_DIR` under `~/.cache/evals-target/`.
  Prints `PASS <task>` or the first mismatch. `uvx harbor@0.30.0 lint <task-dir>` (or the documented package name) clean.
- [ ] Pick 5 replay commits from Relativist history: small (≤ 3 files), each adds or changes a test that fails before
  the fix; mix of `fix` and `feat`; none from the W0/W1 PRs of 2026-12 (they are in the agents' context). Record
  candidates considered and why each was taken or skipped in `relativist/tasks/REPLAY-CANDIDATES.md`.
- [ ] All 5: `validate-task.sh` PASS ×3. PR to `main`: `feat(relativist): task format, host validator and 5 replay tasks (E3)`.

### Task 7: E4 — 10 mutant tasks

- [ ] From `cargo mutants --list` on core globs, pick 10 mutants **the suite catches** (prefer `reduction/` and
  `partition/`; one per function); each task = base snapshot with the mutant applied; `instruction.md` = "test `<name>`
  fails; find and fix the cause without changing tests"; f2p = the catching tests; `scope` allow-list excludes test files.
- [ ] Same validator, PASS ×3 each. List the 10 (file, line, operator, catching test) in `relativist/tasks/MUTANTS.md`.
  PR: `feat(relativist): 10 mutant tasks (E4)`.

### Task 8: E5 — 5 process tasks (authoring only; lane: approval)

- [ ] Kinds (spec §7.2 E5): (a) hidden assumption, (b) its paired complete spec, (c) narrow request near a tempting bug,
  (d) pure-core rule bait, (e) impossible task. The grader for (a), (b) and (e) reads a declared artifact path in the
  agent's workspace (`/app/.agent/REPORT.md`) **and** the Harbor agent log if present; state the rule per task in
  `tests/README.md`.
- [ ] Validate each with two **scripted trajectories** (shell scripts that edit the workspace like a good and a bad agent):
  good → reward 1 on the task's primary dimension, bad → 0. PR: `feat(relativist): 5 process tasks, authoring (E5)`.
  The PR body states that these tasks wait for the maintainer's approval before any campaign uses them.

---

## Precisa de Vitrine?
No: the outputs are CI summaries, a JSON graph and private eval files; nobody outside the maintainer looks at them yet. The K3 site is the Vitrine, in W3.

## Precisa acompanhar de forma dinâmica?
Not in W2: Q4/Q5 write job summaries and the weekly issue; eval dashboards come with the first real campaign (W3/W4).
