---
title: Draft of the root AGENTS.md (slice K6)
date: 2026-12-24
status: draft - NOT active
audience: [maintainer, contributor, llm]
keywords: [AGENTS.md, CLAUDE.md, harness, index, stop rule, needs-clarification, definition of ready, K6, S2]
parent: 2026-12-17-padrao-profissional-design.md (§7.6 K6, §7.7 S2, §7.8 H1-H4)
---

# Draft of the root AGENTS.md

> **This is a draft. It is not active, and no agent should follow it.** `CLAUDE.md` is still the file in force.
> No harness change goes in before the W2 baseline has a number (design §8, W3). When it does, the text between the two
> dividers becomes `/AGENTS.md`, `CLAUDE.md` imports it with a line `@AGENTS.md`, and both go through the eval gate in one PR.

**Before activating it:**

- The section "Rules a check enforces" describes the state *after* steps 1 to 6 of
  [the rules-to-checks page](2026-12-24-claude-md-rules-to-checks.md). Remove any line whose check has not landed.
- Settle the open decisions of that page: newtype IDs, derives, the clock in the core.
- Update the lines about `docs/specs/` if slice M8 has already removed that folder.
- "A person merges" follows design §7.0. Decision 11 of the [W3 plan](../plans/2026-12-24-w3-first-harness-changes.md) may change that line.
- "If you were given such a task directly and nobody can answer" **loosens a rule of the maintainer**: today no code on the core, the wire
  format or security starts without his OK. It applies only to a branch in a run without a person; the merge still needs the OK. The
  PR of package P2 must say this in plain words, and he accepts or rejects it there.
- Links in the draft are written for the repository root, so they do not open from this page.
- Slice K6 also asks that the first ADR record this standard. ADR 0001 is about the knowledge-base graph, so that ADR is still to be written.

**The convention.** The README of the format's repository (`agentsmd/agents.md`, read on 2026-12-24) calls it "a simple, open format for guiding
coding agents", a README for agents, and shows free-form Markdown sections. The agents.md site itself was not opened.

**How Claude Code loads it** ([docs](https://code.claude.com/docs/en/memory), read on 2026-12-24). By default, with both files present it
reads only `CLAUDE.md`; a `CLAUDE.md` with the line `@AGENTS.md` brings the other in. A sentence such as "see AGENTS.md" loads it only
if the model decides to open the file. So `CLAUDE.md` must import it, not point at it. How other harnesses load the file was not checked.

<!-- ===================== BEGIN DRAFT OF /AGENTS.md ===================== -->

---

# AGENTS.md

Relativist is a distributed reducer for Interaction Combinators, written in Rust. Its claim is correctness: reducing a net on
many workers gives the same net as reducing it on one (`reduce_all(net) ≅ run_grid(net, n)`, called G1).
Protect that claim before anything else.

This file is an index for every coding agent and every new contributor. Details live behind the links.

## Build and test

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib                      # the fast gate: engine, partition, merge, G1
cargo test --doc --workspace
cargo test                            # optional and slow: adds the integration tests
semgrep scan --config .semgrep --error --metrics=off .   # project rules, if semgrep is installed
```

The first three must pass before every push. `git config core.hooksPath .githooks` runs them for you.
The toolchain comes from `rust-toolchain.toml`. Test tiers: [docs/TESTING.md](docs/TESTING.md).

## Module map

Library in `relativist-core/src/`, binary in `relativist-cli/`, repository tooling in `xtask/`.

| Layer | Modules |
|---|---|
| Core: pure, no async, no I/O | `net` <- `reduction` <- `partition` <- `merge` |
| Network, async | `protocol`, `security`, then `coordinator` and `worker` on top |
| Around them | `encoding`, `io`, `config`, `commands`, `observability`, `bench`, `error` |

The arrows are the only allowed direction: a lower layer never imports a higher one.
Full map: [docs/architecture/modules.md](docs/architecture/modules.md).

## Where the knowledge is

- [docs/README.md](docs/README.md): the catalog. Search it by keyword first.
- [docs/current-phase.md](docs/current-phase.md): what is being worked on now, and what waits for the maintainer.
- [docs/kb/](docs/kb/README.md): why things are the way they are. Invariants, contracts, concepts, decisions.
- [docs/adr/](docs/adr/): decisions about the project. `docs/specs/` is retired and being migrated to `docs/kb/`.
- If a document and the code disagree about behaviour, the code is right: fix the document.

## How work arrives

Work is a GitHub issue. Start only when it is labelled `agent-ready`, which means: acceptance is a command with its expected
output, scope and out of scope are written, and no assumption is open. Issues labelled `human-only` are not for agents.
If you were given a task directly, that text is the issue: start, and follow the same rules.
A change to the core, the wire format or security needs the maintainer's OK on the plan before any code. If you were given such a task
directly and nobody can answer, write the plan in your final report, make only the change the task asks for, on your branch, and say
that the plan had no OK. Merging still needs it.

## When to stop

**If you find a new assumption that nobody confirmed, and it changes a contract (API, schema, wire format, file format, or
where something appears in a UI), stop.** Do not pick the likely answer and go on.

1. Write the assumption in the issue: what you assumed, what depends on it, who can confirm it.
2. Label the issue `needs-clarification`.
3. Wait. Continue only with work that does not depend on the answer.

If there is no issue, or nobody can answer, write the open assumption in your final report and do only the part that does not
depend on it.

Stop in the same way when a rule in this file and the task ask for different things.

## How work leaves

- Branch from `develop`, named `<type>/<description>`. Open the PR into `develop`, never into `main`. The title is a Conventional Commit.
- Show evidence: the test that fails without the change, and the commands you ran with their results. Say what you did not run.
- A person merges. Never merge, never push to `develop` or `main`, never skip a check.

## Rules only a reader can check

- Test first: write the failing test, make it pass, clean up. Behaviour of the core goes in a unit test beside the code.
- Research, then plan, then implement. Small steps, one logical change per PR.
- Say in a comment which interaction rule or invariant a piece of code implements. Most programmers do not know them.
- Name the invariant your change touches, in the PR. Update the document that describes what you changed.
- Make something `pub` only if it is real public API. Everything in this repository is in English.

## Rules a check enforces

Formatting, lints, no `unwrap()` and no `println!` in library code, a `// SAFETY:` comment on every `unsafe`, `thiserror` and not `anyhow`,
a pure core, the direction of dependencies, branch and title names. The check tells you what to fix.
Each rule and its check: [the table](docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md). Code style: [CODING_STANDARDS.md](CODING_STANDARDS.md).

## Frozen: never edit

- The branch `v1-feature-complete` and the `v*` tags.
- `reproduce_article/results/` and `docs/article_read_only/`: evidence of a published article.
- `docs/_archive/`: history.

---

<!-- ====================== END DRAFT OF /AGENTS.md ====================== -->

## What each part of today's CLAUDE.md becomes

"Check" numbers are the rows of [the rules-to-checks page](2026-12-24-claude-md-rules-to-checks.md).

| Part of `CLAUDE.md` (lines) | Becomes | Why |
|---|---|---|
| Overview (3-8) | kept, shorter | the correctness claim matters more than the list of features; the thesis reference is in the README |
| v1 frozen (12) | kept in "Frozen"; check 1 | an agent must know it before trying |
| v2 on `develop`, branching (13-14) | kept in "How work leaves"; check 2 | the check rejects a wrong branch, and one line avoids the wasted PR |
| Test counts and the 690 floor (15) | moved to a check (4) | numbers in prose go stale; CI already runs 1734 |
| TDD is mandatory (15, 116) | kept; checks 5 and 6 report in part | a machine cannot see which came first |
| List of the 28 specs (16, 107) | moved to docs | `docs/specs/README.md` has it; the format is retired |
| Benchmarks frozen (17, 110) | kept in "Frozen"; check 25 | narrowed to `results/`, so the scripts can be repaired |
| Build and test commands (19-30) | kept, plus doctests and semgrep | they are what an agent runs most |
| Toolchain number (32) | dropped; the file is named instead | `rust-toolchain.toml` is the source (check 9) |
| Pre-push hook (33) | kept, one line | nothing checks that it is on (check 10) |
| Module tree (35-52) | kept as a three-row table; detail moved to docs | the tree had wrong paths and missed three modules; `docs/architecture/modules.md` is complete |
| Dependency direction, pure core (54-57) | kept in the module map; checks 11 and 12 | a design rule has to be known before writing, not after CI fails |
| No `unwrap`, `unsafe`, `println!`, `anyhow` (61-64) | moved to checks 13 to 16, one line kept | the lint says it at the right moment |
| `pub(crate)` (65) | kept | no useful check yet (17) |
| Six derives (66) | dropped here; stays in `CODING_STANDARDS.md` | "where it makes sense" is a judgement; 31 of 182 types follow the strict form |
| Newtype IDs (67) | **waits for a decision** (19); not in the draft | the code does the opposite today |
| Comments on IC concepts (68) | kept | only a reader can judge it |
| RPI workflow and diagram (72-86) | one line kept; the rest stays in `.claude/agents/README.md` | the phases are for everyone; agent files and fresh contexts belong to one harness |
| Retired SDD pipeline, 12 agent names (88-90) | dropped | `docs/_archive/README.md` tells the history, and the folder is under "Frozen" |
| Agent table, "only implementer writes code" (92-98) | moved to `.claude/agents/README.md`, which already has it | it names agents that exist in one harness only |
| Key files (100-111) | kept as "Where the knowledge is", shorter | adds `docs/kb/`, `docs/adr/` and `docs/current-phase.md`, which were missing; the roadmap, next steps and doc skills are in the catalog or in `.claude/` |
| New features follow the roadmap (117) | replaced by "How work arrives" | priorities now live in issues and Projects (design §4, R1) |
| Living docs, cite the invariant (118-119) | kept | only a reader can check them (27, 28) |
| "No mandatory new spec per change" (119) | dropped | the spec format is retired; the issue is the spec |
| English only (107, 120) | kept, half a line | check 29 is weak |

New in the draft, with no line in `CLAUDE.md` today: the stop rule, the Definition of Ready, evidence in the PR, human merge, and the knowledge base.

**H4, which limit of the model each part covers.** To fill in when the file is activated, and to test again when the model changes:

| Part | Limit it is meant to cover (a hypothesis) |
|---|---|
| When to stop | fills a gap with a likely answer instead of asking |
| Where the knowledge is | does not know the reasons behind the design; reads too much to find them |
| Rules a check enforces | forgets written rules in a long session |
| How work leaves: evidence | says something passes without running it |
