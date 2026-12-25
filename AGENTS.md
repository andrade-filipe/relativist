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

The arrows are the only allowed direction: a lower layer never imports a higher one. A few old imports still do; do not add more.
Full map: [docs/architecture/modules.md](docs/architecture/modules.md).

## Where the knowledge is

- [docs/README.md](docs/README.md): the catalog. Search it by keyword first.
- [docs/current-phase.md](docs/current-phase.md): what is being worked on now, and what waits for the maintainer.
- [docs/specs/](docs/specs/README.md): the reference for the design and its invariants (T1-T7, D1-D6, I1-I7, G1). No new spec is
  needed for a change: the format is retired, and the content is moving.
- If a document and the code disagree about behaviour, say so in the PR, and fix the one that is wrong.

## How work arrives

Work is a GitHub issue. Start only when it is labelled `agent-ready`, which means: acceptance is a command with its expected
output, scope and out of scope are written, and no assumption is open. Issues labelled `human-only` are not for agents.
If you were given a task directly, that text is the issue: start, and follow the same rules.
A change to the core, the wire format or security needs the maintainer's OK on the plan before any code. If you were given such a task
directly and nobody can answer, write the plan in your final report, make only the change the task asks for, on your branch, and say
that the plan had no OK. Merging still needs it. This is the only exception to "discuss in the issue before coding" in
[CONTRIBUTING.md](CONTRIBUTING.md).
If the field Effort of the issue is above 3, the first PR proves the riskiest assumption end to end. The volume comes after it.

## When to stop

**If you find a new assumption that nobody confirmed, and it changes a contract (API, schema, wire format, file format, or
where something appears in a UI), stop.** Do not pick the likely answer and go on.

1. Add it to the section "Assumptions to confirm" of the issue, as a new line `- [ ] A2: <assumption> (who or where confirms)`.
2. Check that the issue now has the label `needs-clarification` and not `agent-ready`. If not, set the labels yourself.
   If you cannot edit the issue, write a comment and do the same.
3. Wait. Continue only with work that does not depend on the answer.

If there is no issue, or nobody can answer, write the open assumption in your final report and do only the part that does not
depend on it. Stop in the same way when a rule in this file and the task ask for different things.

## How work leaves

- Branch from `develop`, named `feature/`, `fix/`, `docs/`, `refactor/`, `test/`, `perf/`, `ci/`, `build/` or `chore/` plus a description.
- Open the PR into `develop`, never into `main`. The title is a Conventional Commit, such as `feat(partition): ...`.
- Show evidence: the test that fails without the change, and the commands you ran with their results. Say what you did not run.
- A person merges. Never merge, never push to `develop` or `main`, never skip a check.

## Rules

CI checks formatting, lints, branch and title names, the graph of `docs/kb/`, and the rules in `.semgrep/`, among them: a pure core, no
import of a higher layer in `reduction/` or `protocol/`, a `// SAFETY:` comment on every `unsafe` under `src/`, no `anyhow` (use
`thiserror`), and no print in the library outside the files that write command output (log with `tracing`).
Nothing checks these, so you must:

- Test first: write the failing test, make it pass, clean up. Behaviour of the core goes in a unit test beside the code.
- Research, then plan, then implement. Small steps, one logical change per PR. The number of library tests does not go down.
- No `unwrap()` in production code. No import of a higher layer in `net/`, `partition/` or `merge/`. A `// SAFETY:` comment in tests too.
- Say in a comment which interaction rule or invariant a piece of code implements. Most programmers do not know them.
- Name the invariant your change touches, in the PR. Update the document that describes what you changed.
- Make something `pub` only if it is real public API. Everything in this repository is in English.

All the code rules: [CODING_STANDARDS.md](CODING_STANDARDS.md).

## Frozen: never edit

- The branch `v1-feature-complete` and the `v*` tags.
- `reproduce_article/` and `docs/article_read_only/`: evidence of a published article.
- `docs/_archive/`: history.
