---
title: Every rule of CLAUDE.md, and the check that enforces it (slice H2)
date: 2026-12-24
status: proposal - nothing here is adopted yet
audience: [maintainer, contributor, llm]
keywords: [CLAUDE.md, rules, checks, clippy, semgrep, cargo-deny, ci, hooks, harness hygiene, H2, contradictions]
parent: 2026-12-17-padrao-profissional-design.md (§7.8 H2, §7.4 Q7, §7.10)
---

# Every rule of CLAUDE.md, and the check that enforces it

A rule that nobody checks is a wish. This page takes the 29 rules of `CLAUDE.md`, says what checks each one
today, and proposes the cheapest check for the ones that have none. Read at `e7603e5`, on 2026-12-24.

| Today | Rules | Which |
|---|---|---|
| Something stops a violation | 7 | 1, 2, 3, 7, 8, 9, 21 |
| Checked in part, or only reported | 7 | 5, 6, 11, 12, 14, 24, 28 |
| Nothing checks it | 15 | 4, 10, 13, 15, 16, 17, 18, 19, 20, 22, 23, 25, 26, 27, 29 |

Four rules cannot be checked by a machine at all: 20, 22, 26 and 27. Rules 5, 6, 17 and 18 can be checked only in part.

**Layers.** *Required* blocks the merge. *Informative* reports and never blocks. *Hook* runs on the
developer's or the agent's machine, before CI.

**Two decisions this needs from the maintainer**

1. *Start blocking or start informative?* The design (§7.10) says a new gate starts informative. But a rule put in
   `.semgrep/` blocks at once: the shared workflow runs that folder with `--error` (`rust-ci.yml:174`), inside the
   required check. This page proposes blocking from day one only where the count today is zero, or becomes zero in the same PR.
2. *Before or after the W2 baseline?* The design puts H2 in W3. CI steps, semgrep rules and clippy lints are gates of the
   repository; hooks, `.claude/`, `CLAUDE.md` and `AGENTS.md` are the harness. The second group waits for the
   baseline. Whether the first group may land earlier is the maintainer's call: decision 15 of the
   [W3 plan](../plans/2026-12-24-w3-first-harness-changes.md), default yes. The first question is its decision 7.

## The table

`rust-ci.yml` is the shared workflow in `andrade-filipe/.github`, read at the pinned commit `4925b95`. "Aggregator" is the
job `Check, Lint, Test, Build` (`ci.yml:135-147`), which branch protection requires. S1 to S5, L1, L2, F1 and T1 are written out
[below](#the-checks-written-out). In the proof column, **[ran]** means the command was run for this page and gave that
result; **[not run]** means it was not, because cargo and semgrep were out of bounds while a benchmark was running.

| # | Rule (line in `CLAUDE.md`) | What checks it today | Check to add | Layer | Proof that it works | Cost or risk |
|---|---|---|---|---|---|---|
| 1 | v1 is frozen: do not modify `v1-feature-complete` (12) | GitHub branch lock, admins included; `branch-policy.yml:59-62` rejects PRs into it; a tag ruleset protects `v*` | none | required | `gh api repos/andrade-filipe/relativist/branches/v1-feature-complete/protection --jq .lock_branch.enabled` → `true` **[ran]** | none |
| 2 | Branch from `develop`, PR into `develop`; only `develop`, `release/*`, `hotfix/*` target `main` (14, 115) | `branch-policy.yml:43-57`; its check `validate` is required on both branches | none in code; turn on "do not allow bypass" (Q10) | required | name regex of `branch-policy.yml:47`: `feature/x` matches, `my-branch` does not **[ran]** | `enforce_admins` is off on `develop` and `main`: an admin can merge a red PR |
| 3 | `cargo test --lib` stays green (15, 25, 116) | `ci.yml:37-46` → `rust-ci.yml:119-124` (`nextest run` is line 123); second feature column `ci.yml:52-62`; aggregator | none | required | break one assertion in `reduction/engine.rs`, open a PR → `gate / tests (nextest)` red **[not run]** | none |
| 4 | The 690-test floor never drops (15, 116) | **nothing** counts tests | T1: compare the JUnit count with a committed floor | informative, then required | the grep in T1 on the report of CI run 51441170168 → `1734` **[ran]**; set the floor to 1735 → job red **[not run]** | the floor must be edited when tests are removed on purpose. 690 protects nothing now: CI runs 1734 |
| 5 | TDD: the failing test comes first (15, 116) | in part: `mutants.yml:61` (mutants on changed core lines) and `coverage.yml` report; PR template checkbox | none new. After some green weeks, decide on promoting mutants-on-the-diff for the core | informative | PR #72 weakened one assertion → comment "Missed mutants (3)", score 40% **[ran: read the PR]** | the *order* cannot be seen after a squash. The tools show the test bites, not that it came first. The reviewer checks the rest |
| 6 | Core, engine and invariant behaviour gets a **library unit test** (116) | in part: the mutation job runs `--lib` only (`.cargo/mutants.toml:15`), so behaviour tested only in `tests/` shows up as a missed mutant | none new; same as 5 | informative | move a core test from `src/` to `tests/`, touch the line it covers → a missed mutant in the comment **[not run]** | covers `net`, `reduction`, `partition`, `merge` only |
| 7 | `cargo fmt --check` (23, 116) | `rust-ci.yml:92`; aggregator; `.githooks/pre-push:15` | none | required | add a double space in any `.rs` → `gate / fmt + clippy` red **[not run]** | none |
| 8 | `cargo clippy … -D warnings` (24, 116) | `rust-ci.yml:93`; aggregator; `.githooks/pre-push:18` | add `--workspace` in the shared workflow | required | add an unused variable to `xtask/src/main.rs`: expected green today, red after the change **[not run]** | without `--workspace`, cargo uses `default-members`, and `xtask` is not one (`Cargo.toml:5`), so xtask looks unlinted. Other callers of the shared workflow are affected |
| 9 | Toolchain pinned to 1.96.0 (32) | `rust-toolchain.toml:8`; CI installs from it (`rust-ci.yml:89-90`) | none; stop repeating the number in prose | required | `grep channel rust-toolchain.toml` → `channel = "1.96.0"` **[ran]** | none |
| 10 | Turn on the pre-push gate; run the gate before every push (22, 33) | **nothing** checks that it is on. It is opt-in, and it was off in the clone used for this page | keep opt-in: CI repeats the gate. An agent harness can set it when a session starts | hook | `git config core.hooksPath` → `.githooks` when on; empty here **[ran]** | the hook takes minutes per push; it skips semgrep, doctests and cargo-deny |
| 11 | Dependency direction is inviolable: `net <- reduction <- partition <- merge <- protocol <- coordinator/worker` (54-55) | in part: two unit tests scan `use` lines of two files (`merge/border_graph.rs:1978`, `merge/border_resolver.rs:2898`). **Broken today in 3 places** | S2 now for `reduction/` and `protocol/`; after the 3 fixes, S3 for the rest | required | add `use crate::merge::GridConfig;` to `reduction/mod.rs`, run SG → 1 finding, exit 1 **[not run; the regex finds 0 today: ran]** | the 3 fixes move code between modules. S3 has to skip test code |
| 12 | Core is pure: no async, no tokio, no I/O (57) | in part: the same two tests. A third, `partition/streaming.rs:2053`, checks nothing (see contradiction 7) | S1 | required | add `async fn probe() {}` to `net/mod.rs`, run SG → 1 finding, exit 1 **[not run; the regex finds 0 today, tests included: ran]** | a regex does not see I/O behind a helper in another module. Clock reads are not covered: see contradiction 6 |
| 13 | No `unwrap()` in production (61) | **nothing** | L2: `clippy::unwrap_used`, later `expect_used` | required, after the clean-up | add `Some(1).unwrap();` to a non-test fn, run CL → error naming `unwrap_used`, exit not 0 **[not run]** | 23 sites to fix or justify, 5 of them in the reduction hot path: measure before changing those |
| 14 | No `unsafe` without `// SAFETY:` (62) | in part: `.semgrep/spec22.yml:18-28` bans `unsafe` in the four core folders. Elsewhere nothing. **1 site breaks it**: `bench/memory_probe.rs:212` | S4, plus `clippy::undocumented_unsafe_blocks` | required | an emulation of S4 on `memory_probe.rs` flags line 212 only, and passes 195 and 218 **[ran, in Python]** | **clippy alone would pass by mistake**: all 3 production blocks are Windows-only and CI lints on Linux |
| 15 | No `println!`; use `tracing` (63) | **nothing** | L1: `clippy::print_stdout`, `print_stderr`, `dbg_macro` | required | add `println!("x");` to `net/core.rs`, run CL → error naming `print_stdout` **[not run]** | 115 sites today in 3 files, all CLI or report output: allow them there, with a reason, or move them to `relativist-cli` |
| 16 | `thiserror`, not `anyhow` (64) | **nothing**; not violated today | S5 | required | add `anyhow = "1"` to `relativist-core/Cargo.toml`, run SG → 1 finding **[not run; 0 today: ran]** | `cargo-deny` bans fit worse: `anyhow` is already in `Cargo.lock` through 6 third-party crates, which would each need an exception |
| 17 | `pub(crate)` unless truly public API (65) | **nothing** | none now. `cargo-semver-checks` or `cargo-public-api` after the crates.io decision (C7) | informative | not defined yet | rustc's `unreachable_pub` would say little: every module is `pub mod` (`lib.rs:8-50`). Until then, the reviewer |
| 18 | The six derives on public types (66) | **nothing** | reword the rule first; then only rustc's `missing_debug_implementations` | informative | add a `pub struct` with no `Debug` → warning **[not run]** | 31 of 182 public types have all six, and many must not (sockets, tokens). A strict check would be wrong |
| 19 | IDs are newtypes (67) | **nothing**; the code does the opposite | decide first. If the rule stays: a semgrep regex `\btype\s+\w*Id\s*=\s*(u8\|u16\|u32\|u64\|usize)\b` | required, after the decision | the regex finds the 5 aliases of today **[ran]** | real newtypes touch the whole engine and the serialized types. Dropping the rule costs one line |
| 20 | Comment the IC concepts (68) | **nothing** | **not machine-checkable** | - | - | who checks: the reviewer; CodeRabbit can only hint |
| 21 | `docs/rpi/` is disposable and never committed (85) | `.gitignore:73` | none | - | `git check-ignore -v docs/rpi/PLAN.md` → `.gitignore:73:/docs/rpi/` **[ran]** | `git add -f` still works; low risk |
| 22 | Every change follows Research → Plan → Implement, in fresh contexts (72-83, 118) | **nothing**; a checkbox in the PR template | **not machine-checkable** | - | - | who checks: the contributor. It is a way of working, not a property of the result |
| 23 | `docs/_archive/` is read-only (88-90, 111) | **nothing**. PR #49 added 3 files there after it was frozen | F1 | required | the filter of F1 on PR #49 → 3 paths; on PR #45 → none **[ran]** | slice M8 removes the folder: that PR must edit the list in F1, in plain sight |
| 24 | Only `implementer` writes code (98) | in part: `researcher.md:4` and `planner.md:4` list no Edit or Write tool, but both have Bash | none in CI. If kept, a harness hook that denies writes for those two agents | hook | ask `planner` to edit a file → denied **[not run]** | works in one harness only. Low value: the PR is reviewed whoever wrote it |
| 25 | `reproduce_article/` is frozen (17, 110) | **nothing** in CI. Three `checksums.sha256` files exist, and no job runs them | F1 for `results/` | required, plus hook | same as 23 | today's checksums cannot be the check: one of the three does not match (see contradiction 11) |
| 26 | New features follow the roadmap (117) | **nothing**; `intake.yml` checks the form of an issue, not its priority | **not machine-checkable** | - | - | who checks: the maintainer, when he labels an issue `agent-ready` |
| 27 | Cite the spec or invariant a change touches; no new spec per change (107, 119) | **nothing** | **not machine-checkable**. K8 will cover the related part: each invariant has a test | - | - | who checks: the reviewer and the PR template |
| 28 | Update the living docs (82, 118) | in part: `ci.yml:107-129` runs `cargo xtask kb check`, which reports and exits 0, on `docs/kb/` only | `cargo xtask kb check --strict` when K2 lands; an offline link check with `lychee` | informative, then required | point a `depends_on` at an id that does not exist → `--strict` exits 1 **[not run; documented in `xtask/README.md`]** | nobody can check that a doc *should* have changed. The reviewer does |
| 29 | Specs and code always in English (107, 120) | **nothing** | a semgrep regex for accented Portuguese letters in `.rs` | informative | today it finds `encoding/recipe.rs:6` and `:345` ("mínimo"), plus one test string in `xtask` **[ran]** | misses Portuguese without accents; flags names. Low value, last in the queue |

SG = `semgrep scan --config .semgrep --error --metrics=off --max-target-bytes 0 .`, the command CI runs.
CL = `cargo clippy --all-targets --all-features -- -D warnings`.

**Not in the table, because they are facts and not rules:** the overview, the list of specs, the module map, the list of key
files, and the note that the full `cargo test` is optional. Facts go stale instead of being broken; several have, see below.

## The rules of the new AGENTS.md, and what checks each

The table above follows today's `CLAUDE.md`. This one follows the `AGENTS.md` of #93 (`f7ea4c1`), read on 2026-12-25, in its order.
**Blocks** means the merge stops. **Reports** means someone sees it and may ignore it. **No check** means only a reader can catch it.
"After #91" and "after #99" are open pull requests: until they merge, those lines are **no check** on `develop`.

| Rule in `AGENTS.md` | What runs | Effect |
|---|---|---|
| Format, clippy and library tests pass before every push | CI: `gate / fmt + clippy`, `gate / tests (nextest)`; the `pre-push` hook, if turned on | blocks the merge; the push itself only with the hook |
| Lower layers never import higher ones | semgrep `direction-reduction`, `direction-protocol`, after #91 | blocks for those two folders; no check for the other imports |
| The core has no async and no I/O | semgrep `core-is-pure`, after #91 | blocks |
| If a document and the code disagree, say so | nothing | no check |
| Start only on an issue labelled `agent-ready` | `intake.yml` checks the form of an issue and takes the label away; it runs only once the file is on `main` (#80) | no check until then; after it, reports. No check that a PR has such an issue |
| Issues labelled `human-only` are not for agents | nothing | no check |
| Core, wire format and security need an OK on the plan | nothing; the maintainer approves every PR | no check before the code, a person before the merge |
| Effort above 3: prove the riskiest assumption first | a review line for CodeRabbit in #93, once that app is installed | reports |
| Stop on an unconfirmed assumption that changes a contract | `intake.yml`, for assumptions written in the issue, once it is on `main` (#80) | no check until then; after it, reports. No check for one that nobody wrote down |
| Stop when a rule and the task ask for different things | nothing | no check |
| Branch names, PR into `develop`, Conventional Commit title | `branch-policy.yml`, required check `validate` | blocks |
| Show evidence, and say what was not run | nothing; the PR template asks for evidence only after #83 | no check |
| Never merge, never push to `develop` or `main`, never skip a check | branch protection: 1 approval and 2 required checks | blocks, except for an admin (`enforce_admins` is off) |
| Test first | `mutants.yml`, on changed core lines; `coverage.yml`, total coverage against `develop` | reports that a test is weak, not that it came late |
| A core test sits beside the code | the mutants job runs only the library tests | reports |
| Research, plan, implement; one logical change per PR | nothing | no check |
| The number of library tests does not go down | nothing; T1 below | no check |
| No `unwrap()` in production code | nothing; L2 below, 23 places to fix first | no check |
| `// SAFETY:` on every `unsafe` | semgrep `spec22-r31-no-unsafe-in-spec22-modules` for the core; `unsafe-needs-safety-comment`, after #99 | blocks |
| `thiserror`, not `anyhow` | semgrep `no-anyhow`, after #99 | blocks |
| `tracing`, never `println!` | semgrep `no-print-in-the-library`, after #99, with three files left out | blocks elsewhere in the library |
| Say which interaction rule or invariant the code implements | nothing | no check |
| Name the invariant in the PR, update its document | nothing; the PR template asks to update living docs, not to name the invariant | no check |
| `pub` only for real public API | nothing | no check |
| Everything in English | nothing | no check |
| Frozen: the v1 branch and the `v*` tags | branch lock, `branch-policy.yml`, tag ruleset | blocks; an admin can bypass the tag ruleset |
| Frozen: `reproduce_article/`, `docs/article_read_only/`, `docs/_archive/` | nothing; F1 below waits for #52 and for the release path, and of `reproduce_article/` it covers only `results/` | no check |

**What this asks of #93.** Its section "Rules" says nothing checks `SAFETY`, `anyhow` and `println!`. That is true until #99 merges, and
wrong after it: whichever of the two merges last moves those three to the sentence about what CI checks.

## Violations today, and how they were counted

| Rule | In production code | Where |
|---|---|---|
| 11, direction | **3** | `partition/helpers.rs:7` imports `crate::merge::GridConfig`; `net/core.rs:921` and `:933` call `crate::protocol::bincode_v2` |
| 12, async, tokio, I/O | 0 | clock: 15 `Instant::now()` in `merge/grid.rs` |
| 13, `.unwrap()` | **23** | bench 14, reduction 5, net 2, partition 1, protocol 1 |
| 13, wider reading in `CODING_STANDARDS.md` | about **22** `.expect(` and **16** `panic!` (a second script counted 21 and 15) | expect: partition 7, encoding 5, merge 4, worker 3, others 3. panic: merge 9, partition 4, others 3 |
| 14, `unsafe` without `SAFETY` | **1** of 3 blocks | `bench/memory_probe.rs:212` |
| 15, print macros in `relativist-core` | **115** | 110 `println!`, 1 `print!`, 4 `eprintln!`: `commands.rs` 87, `io/mod.rs` 17, `bench/validate.rs` 11 |
| 16, `anyhow` | 0 | - |
| 18, all six derives missing in part | 151 of 182 public structs and enums | 28 do not derive `Debug`; 3 of those write it by hand |
| 19, bare-integer IDs | **5** aliases | `AgentId` and `PortId` (`net/types.rs:11`, `:18`), `WorkerId` (`partition/types.rs:11`), `TimerId` (`coordinator.rs:26`), `CommutationId` (`merge/border_resolver.rs:292`) |

Paths are under `relativist-core/src/`.

**Method.** A throwaway Python script read every `.rs` file under the `src/` folders. It blanked comments and string contents,
then removed every item under `#[cfg(test)]`, `#[cfg(all(test, …))]`, `#[test]` and `#[tokio::test]`, and the 5 files that exist only
as test modules. Then it matched regular expressions. This matters: a plain `grep` for `.unwrap()` gives 884, not 23.

**Limits.** This is text matching, not type checking. Clippy can give slightly different numbers. Code behind
`#[cfg(debug_assertions)]` and `#[cfg(windows)]` counts as production. Direction was matched on `crate::<module>` paths; the `super::super`
paths in the core were checked by hand and are only in tests.

## The checks, written out

All drafts. None was run under semgrep or clippy. The YAML parses, and the patterns of S1, S2, S4 and S5 were run in Python: each one
matches a violating example, and the hit counts in the comments are from the real files.

**S1 to S5: a new file `.semgrep/core.yml`.** CI already loads the whole folder, so no workflow changes.

```yaml
rules:
  - id: s1-core-is-pure                       # rule 12: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: The core (net, reduction, partition, merge) has no async, no tokio and no I/O. Move this up to protocol/ or to the caller.
    paths:
      include: [relativist-core/src/net/, relativist-core/src/reduction/, relativist-core/src/partition/, relativist-core/src/merge/]
    pattern-either:
      - pattern-regex: (?m)^\s*(?:pub\s+)?use\s+(?:tokio|async_trait|futures)\b
      - pattern-regex: \btokio::(?:sync|net|fs|io|runtime|task|spawn)\b
      - pattern-regex: \basync\s+(?:fn|move|\{)|\.await\b
      - pattern-regex: \bstd::(?:fs|io|net|process|env|thread)\b
      - pattern-regex: \buse\s+std::\{[^}]*\b(?:fs|io|net|process|env|thread)\b

  - id: s2-direction-reduction                # rule 11: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: reduction/ must not import partition, merge, protocol, coordinator or worker.
    paths: { include: [relativist-core/src/reduction/] }
    pattern-regex: \bcrate::(?:\{[^;]*?\b)?(?:partition|merge|protocol|coordinator|worker)\b

  - id: s2-direction-protocol                 # rule 11: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: protocol/ must not import coordinator or worker.
    paths: { include: [relativist-core/src/protocol/] }
    pattern-regex: \bcrate::(?:\{[^;]*?\b)?(?:coordinator|worker)\b

  - id: s4-unsafe-needs-safety-comment        # rule 14: 1 hit today, fix it in the same PR
    languages: [regex]
    severity: ERROR
    message: Say why this unsafe block is sound, in a // SAFETY comment right above it.
    paths: { include: [relativist-core/src/, relativist-cli/src/] }
    patterns:
      - pattern-regex: \bunsafe\s*\{
      - pattern-not-regex: //\s*SAFETY:[^\n]*\n(?:[ \t]*//[^\n]*\n)*[^\n]*\bunsafe\s*\{

  - id: s5-no-anyhow                          # rule 16: 0 hits today
    languages: [regex]
    severity: ERROR
    message: Use a thiserror enum, not anyhow, in these crates.
    paths: { include: [relativist-core/Cargo.toml, relativist-cli/Cargo.toml] }
    pattern-regex: (?m)^\s*(?:anyhow|eyre|color-eyre)\b
```

**S3, direction for `net/`, `partition/` and `merge/`.** Same idea, but tests in those folders import higher layers on purpose
(raw matches: 30, 17 and 61; in production: 2, 1 and 0). So the rule must skip `#[cfg(test)]`. Try, in this order:
semgrep in Rust mode with `pattern-not-inside` on the test module; if that does not parse well, extend the existing
`merge/internal/pure_core_guard.rs` to every core file. The strongest answer is a separate crate for the core, where the compiler
refuses the import. That is a larger change and needs its own decision.

**L1 and L2, two attributes at the top of `relativist-core/src/lib.rs`.**

```rust
#![cfg_attr(not(test), deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro))] // L1
#![cfg_attr(not(test), deny(clippy::unwrap_used))]                                           // L2, later expect_used
```

`not(test)` leaves unit tests alone, and an attribute in `lib.rs` does not reach `tests/` or `benches/`. A justified exception is
`#[expect(clippy::unwrap_used, reason = "…")]` at the site. The lint names exist in the clippy of the pinned toolchain (checked in the binary).

**F1, frozen paths: one step in `branch-policy.yml`,** whose check is already required. It needs `pull-requests: read`.

```yaml
- name: Frozen paths
  env:
    GH_TOKEN: ${{ github.token }}
    PR: ${{ github.event.pull_request.number }}
    BASE: ${{ github.base_ref }}
    HEAD: ${{ github.head_ref }}
    HEAD_REPO: ${{ github.event.pull_request.head.repo.full_name }}
    FROZEN: '^(reproduce_article/results|docs/article_read_only|docs/_archive)/'
  run: |
    set -euo pipefail
    # The release PR: its files were checked on the way into develop.
    if [ "$BASE" = main ] && [ "$HEAD" = develop ] && [ "$HEAD_REPO" = "$GITHUB_REPOSITORY" ]; then
      echo "frozen paths: skipped, develop -> main"; exit 0
    fi
    expected=$(gh api "repos/$GITHUB_REPOSITORY/pulls/$PR" --jq .changed_files)
    gh api --paginate "repos/$GITHUB_REPOSITORY/pulls/$PR/files" \
      --jq '.[] | [.filename, (.previous_filename // "")] | @tsv' > "$RUNNER_TEMP/files"
    seen=$(wc -l < "$RUNNER_TEMP/files")
    echo "frozen paths: examined $seen of $expected files"
    if [ "$seen" -eq 0 ] || [ "$seen" -ne "$expected" ]; then
      echo "::error::The file list is empty or incomplete."; exit 1
    fi
    # grep exits 1 for "no match". 0 is a frozen file; 2 is a broken pattern, which must not pass.
    rc=0; tr '\t' '\n' < "$RUNNER_TEMP/files" | grep -E "$FROZEN" || rc=$?
    if [ "$rc" -ne 1 ]; then echo "::error::This PR changes frozen files, or the pattern is invalid."; exit 1; fi
```

**Why it skips the release PR.** `branch-policy.yml` also runs on `develop` → `main`, and that PR carries the three files under
`docs/_archive/github-templates/` that #49 added. Without the skip, the required check `validate` would block the release. The skip asks
for all three conditions, because a fork can also name its branch `develop`.

**Before it lands, two things:**

1. **The maintainer confirms the release path.** `docs/MAINTAINER-GITHUB-SETUP.md` §9 still says to cut `release/x.y.z` from `develop` and
   open that into `main`. Such a PR is still checked and would be red, even after `develop` is merged into `main`: `main` requires linear
   history, so that merge is a squash or a rebase, and the next PR still lists those files. ADR 0002 has releases go `develop` → `main`
   directly. If he confirms it, §4.1 and §9 of that page are corrected first. A branch cut from `main` that goes back into `develop` has
   the same problem.
2. PR #52 (an open draft on 2026-12-24) adds two files under `docs/_archive/backlog/`. Merge it first, or move them.

To change a frozen path on purpose, edit the list in the same PR, so the reviewer sees it. If the API does not return every file (it is
said to list at most 3000 per PR; from memory, not checked), the count does not match and the step fails instead of passing.
This version of the step was **not run**. Proof to ask for: a PR that touches a frozen file is red, a normal PR prints
`examined N of N`, a PR with a broken pattern (an unclosed parenthesis) is red, and the release PR prints `skipped`.

**T1, test floor: one job in `ci.yml` after `gate`.** Download the `junit` artifact that `gate` already uploads, read the count,
compare it with a number committed in the repo. No build.

```bash
grep -oE '<testsuites [^>]* tests="[0-9]+"' "$JUNIT" | grep -oE '[0-9]+"$' | tr -d '"'   # 1734 on run 51441170168
```

## Contradictions found

1. **What the gate is.** `CODING_STANDARDS.md:12-20` says CI enforces the full `cargo test`, and clippy without `--all-targets`; the PR
   template repeats both. CI, `CLAUDE.md:15` and `CONTRIBUTING.md:97-103` say `cargo test --lib` and `--all-targets`.
   `CONTRIBUTING.md:34` and `:168` speak of "three gates"; the aggregator needs five jobs (`ci.yml:138`), with doctests, semgrep, cargo-deny,
   the release build and the xtask tests. "On every feature profile" (`:169`) is also wrong: tests run on the default features and on `streaming-no-recycle`.
2. **`println!`.** `CLAUDE.md:63` allows none. `CODING_STANDARDS.md:30-32` allows it only in `relativist-cli`. The code prints
   from `relativist-core`, because the subcommands live there (`commands.rs`).
3. **Newtype IDs.** `CLAUDE.md:67` and `CODING_STANDARDS.md:36` give `struct AgentId(u32)` as the example. The code has
   `pub type AgentId = u32`, and so do SPEC-02 (line 156) and, for `WorkerId`, SPEC-04 (line 156). SPEC-21 (line 362) says both are newtypes.
4. **`unwrap` or more.** `CLAUDE.md:61` bans `unwrap()`. `CODING_STANDARDS.md:27` also bans `expect()` and `panic!`. The code has 23, about 22 and about 16.
5. **"Inviolable" direction.** `CLAUDE.md:54` and `CODING_STANDARDS.md:47-54` call it inviolable. Three lines break it.
6. **"No I/O" and the clock.** The core reads the clock 15 times in `merge/grid.rs`, for metrics. The rule does not mention clocks. The CodeRabbit
   instructions (#78) accept a clock that only feeds metrics. Write that in the rule, or move the clock out of the core.
7. **A test that proves nothing.** `partition/streaming.rs:2053` says the module would not compile if it used tokio. But tokio is a normal
   dependency of the crate (`relativist-core/Cargo.toml`), so it would. S1 replaces it.
8. **"The code rules CI enforces"** (`CLAUDE.md:103`, about `CODING_STANDARDS.md`). Of its Rust rules, CI enforces one, in part: no `unsafe` in the core.
9. **Commit types.** `CODING_STANDARDS.md:74` lists 6, `CONTRIBUTING.md:37-38` lists 8, `branch-policy.yml:65` accepts 10 (adds `build` and `revert`).
10. **Review and bypass.** `CONTRIBUTING.md:50-51` says a PR needs a maintainer review via `CODEOWNERS`. Code-owner review is off, and admins can
    bypass (GitHub settings, read on 2026-12-24). `CLAUDE.md:115` says *only* three kinds of branch may target `main`; `branch-policy.yml:34-41`
    exempts Dependabot, and PRs #4, #5 and #6 went that way.
11. **What is frozen.** `CLAUDE.md:17` freezes all of `reproduce_article/`; line 110 freezes "the data". And in
    `results/extended/v1_stress/`, 3 of the 6 files (`phase2_stress_*.csv`) do not match their own `checksums.sha256`. `phase2_stress_detail.csv`
    has had the same content since the first commit that holds it (`6a3dc98`), so that recorded sum was never right in git. The other two checksum files pass (171 and 142 files).
12. **The v1 tag.** `CLAUDE.md:12` pairs the frozen branch with the tag `v0.10.0-bench`. The branch is 20 commits past the tag.
13. **Specs.** `CLAUDE.md:16` and `:107` present 28 live specs. `docs/specs/README.md` says the format is retired and being migrated.
    `CLAUDE.md` mentions neither `docs/kb/` nor `docs/current-phase.md`.
14. **Module map.** `CLAUDE.md:37-52` shows one `src/` with `main.rs`. The code is in `relativist-core/src/` and `relativist-cli/src/main.rs`. The map omits
    `coordinator.rs`, `worker.rs` and `commands.rs`. It calls `security/` and `observability/` feature-gated; only TLS and the metrics modules are.
15. **Priorities.** `CLAUDE.md:117` says the roadmap file sets them. The design (§4, R1) says GitHub Issues and Projects do.
16. **Smaller ones.** `CONTRIBUTING.md:118` asks for stable Rust, the repo pins 1.96.0. `CONTRIBUTING.md:134-135` says the hook runs fmt and clippy; it also
    runs the library tests. `GOVERNANCE.md:14` and `.claude/agents/researcher.md:19` point to `docs/ROADMAP.md`; the file is `docs/roadmap.md`.
    `.claudeignore` names `docs/*/archive/**`, which does not cover `docs/_archive/` (slice H3).

## Order of adoption

Cheapest and most valuable first. One PR per line.

| Order | What | Rules | Why here |
|---|---|---|---|
| 1 | S1 and S2: pure core, and direction for `reduction/` and `protocol/` | 11, 12 | one new file, zero hits today, protects the main design rule |
| 2 | F1: frozen paths, after #52 is merged or moved | 23, 25 | one step; protects evidence that cannot be made again; the rule was already broken once |
| 3 | S4 and S5: `SAFETY` comments, no `anyhow` | 14, 16 | same file as 1, plus one comment to write |
| 4 | L1: no print macros | 15 | one attribute and three local exceptions, no change in behaviour |
| 5 | Fix the 3 direction breaks, then S3 | 11 | small refactor in the core, so it takes the approval lane (design §9) |
| 6 | L2: `unwrap_used`, then `expect_used` | 13 | 23, then about 22 sites; benchmark the 5 in `reduction/` |
| 7 | Correct the documents: contradictions 1, 9, 10, 14, 16 | - | no code, but **part of package P2** (Task 20 of the W3 plan): agents are sent to `CODING_STANDARDS.md`, so correcting it is a harness change and waits for the baseline, like `CLAUDE.md` |
| 8 | Decide: newtype IDs, derives, clock in the core | 12, 18, 19 | a rule the code does not follow teaches readers to ignore rules |
| 9 | T1: test floor. `--workspace` for clippy | 4, 8 | useful, but review already sees most of it |
| 10 | `kb check --strict` and the link check, with K2. Promote mutants on the diff | 5, 6, 28 | needs some green weeks first (design §7.10) |
| 11 | Hooks for agents: deny edits in frozen paths, turn on pre-push | 10, 24, 25 | harness change: only after the W2 baseline has a number |

The design asks for the rule-to-check table in `AGENTS.md` (H2) and also wants that file at 40 to 100 lines (K6). Both cannot hold: this table is too long.
Proposal: `AGENTS.md` links here.

## Not verified

- No semgrep rule and no clippy attribute on this page was executed. The regular expressions were run in Python, or with `git grep`, on the real files.
- F1 as written now was not run. Only its path filter was, on PRs #49 and #45.
- That `xtask` is not linted in CI comes from reading `Cargo.toml` and the workflow, not from a run.
- Where the number 690 comes from. Counting test attributes gives 681 at the tag and 702 at the head of the v1 branch; the suite was not run.
- The "~90 `run_grid` tests" of `CLAUDE.md:15`. In the CI report, 40 tests have `run_grid` in their name; others may use it without saying so.
