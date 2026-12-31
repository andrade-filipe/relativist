---
type: fact
description: "Partly out of date, open the note: Issue forms and `SPEC_TEMPLATE.md` come from the shared `andrade-filipe/.github` repo because this repo has no `.github/ISSUE_TEMPLATE/`; form changes show only once on its default branch."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L202-L259" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:27Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:27Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The forms still come from the shared repo, but the default branch GitHub reads them from is now `develop`, not `main` (docs/MAINTAINER-GITHUB-SETUP.md §4.4), and the PR template no longer has an RPI/gates checklist or states more than the target-branch rule and the state-of-the-work sections (.github/PULL_REQUEST_TEMPLATE.md).

- Issues are on by default. Issue forms (task, bug, spike) and the one-page `SPEC_TEMPLATE.md` are community defaults from [`andrade-filipe/.github`](https://github.com/andrade-filipe/.github). Retired Markdown templates: `docs/_archive/github-templates/`.
- GitHub reads issue forms from the default branch (`main`), so a change appears after it reaches `main`.
- `.github/PULL_REQUEST_TEMPLATE.md` states the GitFlow-lite target-branch rule and the RPI/gates checklist.
- Consider enabling Discussions for Q&A.
- Insights → Community Standards should be all green: README, LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, issue and PR templates, CODEOWNERS.
- Nice-to-have: a root `CITATION.cff` ("Cite this repository" button), once the article's final citation/DOI is known.
