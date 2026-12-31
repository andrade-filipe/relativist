---
type: fact
description: "The admin-only `v*` creation rule is expected to reject release-plz's tag push by the machine account; the fix is still the maintainer's open choice after spike S5."
sources: [{ resource: "90037db:docs/adr/0002-release-model.md#L79-L93,L94-L111" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The `creation` rule on `v*` is bypassed only by the admin role (read from the API 2026-12-18). The machine account has write access, not admin. An admin PAT is not proposed: it defeats D2.

Ruleset bypass actors per GitHub: repository admins, maintain or write roles (or custom write-based roles), teams, GitHub Apps, Dependabot; not individual users. A personal repo has one owner plus write collaborators, with no maintain or admin level listed for them. ([rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository), [permission levels](https://docs.github.com/en/account-and-profile/setting-up-and-managing-your-personal-account-on-github/managing-user-account-settings/permission-levels-for-a-personal-account-repository))

Options:
- (a) Add the **write** role as bypass actor. Acceptance by the personal-repo UI/API is not verified; any writer could then create, move or delete `v*` tags.
- (b) Drop `creation`, keep `deletion`, `update`, `non_fast_forward`: tags stay immutable but writers can create them; a stray `v*` tag would trigger `release.yml`.
- (c) release-plz only opens the PR; the maintainer runs `git tag` and pushes after merging. Ruleset unchanged, tag automation lost.
- (d) A GitHub App for release only: an eligible bypass actor, so no blanket writer bypass, which ranks it above (a); it reopens part of D2, maintainer's call.

Not verified: any way for release-plz to tag under the maintainer's identity without a stored admin secret.
