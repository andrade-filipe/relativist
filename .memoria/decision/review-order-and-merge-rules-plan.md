---
type: decision
description: "Plan: deterministic gates first, AI review (CodeRabbit) second, human merge last, with required checks replacing an approval a solo maintainer cannot give."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L85-L132" }, { resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L278-L297" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
---
Order matters: **deterministic gates first** (cheap, reproducible, cannot be argued with), **AI review second** (CodeRabbit, free on this public repo), **human last** (merge).

That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.

- **Q9, CodeRabbit** (human installs the app; decision D4): `.coderabbit.yaml` with path instructions: pure core under `relativist-core/src/{net,reduction}`, SPEC references, "skip style" (fmt/clippy own it), cite KB node ids once K2 lands. Done: it comments on the next PR.
- **Q10, merge rule** (human): the 1-approval rule on `develop` and `main` cannot be met by a solo maintainer, so every merge is an admin bypass. Replace it with required checks plus CODEOWNERS review for PRs from the agent identity (W1 plan: a ruleset, D2); 0 required approvals for the owner's own PRs; no admin bypass by default; linear-history setting and merge method consistent with release PRs (#26 and #28 used merge commits). Done: a PR with a red required check cannot merge, a green one merges without bypass.
  - The two required-check lists differ. W1 plan (2026-12-18): fmt, clippy, lib tests, deny, zizmor. Spec (the gates of its §7.10): fmt, clippy, lib tests, doctests, deny licenses/bans/sources, semgrep (after triage), branch-policy.
- **Q11, PR template** (agent): "Closes #N", evidence (a test that fails without the change), AI cost and run link, "I read and understand every line" checkbox.

This is a plan; the protection actually set is recorded in decision/main-develop-protection.
