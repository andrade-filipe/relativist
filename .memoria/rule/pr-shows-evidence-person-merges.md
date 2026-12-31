---
type: rule
description: "Partly out of date, open the note: A PR shows the test that fails without the change and the commands run with results, and says what was not run; \"a person merges\" was the rule until 2026-12, and now GitHub merges into `develop` once the required checks and an automatic review pass."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L106-L135" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** AGENTS.md is no longer an inactive draft and does not say a person merges or that an agent never merges: an agent works until the change is merged, and GitHub merges on the three green checks (AGENTS.md, CONTRIBUTING.md "Review").

How work leaves.

From the AGENTS.md draft (not active):
- Branch from `develop` as `<type>/<description>`; PR into `develop`, never `main`; title is a Conventional Commit.
- Show evidence: the test that fails without the change, and the commands run with results. Say what you did not run.
- A person merges. Never merge, never push to `develop` or `main`, never skip a check.
- Test first: failing test, make it pass, clean up. Core behaviour goes in a unit test beside the code.
- Research, then plan, then implement; small steps, one logical change per PR.
- Say in a comment which interaction rule or invariant the code implements: most programmers do not know them.
- Name the invariant the change touches in the PR, and update the document that describes what changed.
- Make something `pub` only if it is real public API. Everything in the repository is in English.

That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.
That research, plan, implement (the RPI pipeline) is the mandatory way of working was the rule until 2026-12; now no pipeline is mandatory, and a change is held to the required checks and the automatic review.

The draft's "Rules a check enforces" lists formatting, lints, no `unwrap()`/`println!` in library code, `// SAFETY:` on every `unsafe`, `thiserror` not `anyhow`, a pure core, dependency direction, and branch and title names (the check says what to fix). **That is the target state** after steps 1–6 of `docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md`. That page (not the draft) records the state on 2026-12-25: nothing checked `unwrap()`, and several other checks waited for PRs #91 and #99, then open. Both are now in `develop` (read on 2026-12-26), and `.semgrep/` holds their rules:
- `core-is-pure`.
- `direction-reduction` and `direction-protocol`; the direction of `net/`, `partition/` and `merge/` is not covered yet.
- `unsafe-needs-safety-comment` and `no-anyhow`.
- `no-print-in-the-library`, which leaves out `commands.rs`, `io/mod.rs` and `bench/validate.rs`.

Still, no semgrep rule or clippy lint in the repository checks `unwrap()`. See fact/agents-md-rules-that-block and fact/agents-md-rules-without-check. Code style: `CODING_STANDARDS.md`.
