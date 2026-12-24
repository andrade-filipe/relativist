<!--
GitFlow-lite: open this PR against `develop` (not `main`).
Only `develop`, `release/*`, or `hotfix/*` may target `main`.
The `branch-policy` check enforces this — a PR into `main` from a feature branch
will be rejected automatically.
-->

## Summary

What does this change and why? (One or two sentences.)

<!--
Add the issue number to the line below. Replace the whole line with "Refs #N" if this is only part of the work, or with
"No issue:" and why. GitHub ignores the keyword on a PR into `develop`. To close the issue once the change reaches
`main`, the merge commit must say "Closes #N" too.
-->
Closes #

## Evidence

<!--
Behavior change: the test that fails without this change, its failing output, and its passing output.
Anything else: the command you ran and what it printed, or "written, not tested" if you ran nothing.
-->

## AI use

<!-- Delete what does not apply. Using no AI is fine, and so is not knowing the cost. -->

- Tool and model:
- Cost and run link, if there is one (never paste a key or a private link):
- Reviewed by (someone, or an agent, that did not write it):
- [ ] A person read and understands every line of this PR, including the ones an agent wrote. An agent leaves this box empty.

## Target branch

- [ ] This PR targets **`develop`** (feature/fix work), **or** it is a `release/*` / `hotfix/*` PR into `main`.

## Workflow (RPI + TDD)

- [ ] **TDD**: behavioral changes arrived test-first (a test that would have failed before this
      change). Core/engine behavior is covered by a **library unit test** (the `cargo test --lib`
      gate). N/A for docs/CI-only changes.
- [ ] Followed Research → Plan → Implement (or it's a trivial change).
- [ ] If this touches the model (the six interaction rules, partition/merge, the
      SPEC-01 invariants, or the `reduce_all ≅ run_grid` contract), an issue was
      opened to discuss first (see `GOVERNANCE.md`).

## Gates (CI enforces these)

- [ ] `cargo test` passes — no regression in the test count.
- [ ] `cargo clippy --all-features -- -D warnings` is clean.
- [ ] `cargo fmt --check` passes.

## Docs

- [ ] Living docs updated for any behavior/flag/module change, per the
      [`doc-curator`](../.claude/skills/doc-curator/SKILL.md) standard (frontmatter +
      the catalog `docs/README.md` stay in sync). N/A if no behavior change.

## Notes

Anything reviewers should know (trade-offs, follow-ups, screenshots, …).
