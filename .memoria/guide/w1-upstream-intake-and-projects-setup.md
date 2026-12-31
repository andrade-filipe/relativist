---
type: guide
description: "Partly out of date, open the note: W1 sets up in order: publish `.github` with labels, issue forms and spec template, the `intake` gate, then the two GitHub Projects; each step ends in an observable check."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-18-w1-upstream-and-paved-road.md#L39-L84" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** Agents now label a question for the maintainer `needs-owner` (`AGENTS.md`), but `needs-clarification` is not fully retired, because `.github/workflows/intake.yml` still calls the shared intake gate, which its comment says applies that label to incomplete issues.

Record gate answers in `docs/superpowers/specs/2026-12-17-padrao-profissional-grelha.md`. Tasks 1–3 are blocked until `.github` may be published.

**1. Publish `.github` (U1)**
- Re-run the draft's checks: `node tests/intake.test.mjs` (7/7), `zizmor .github/workflows` (clean).
- Create the public repo, push `main`, add secret `LABELS_TOKEN` (fine-grained PAT: Issues RW on the owner's repos).
- `gh workflow run label-sync.yml` (dry-run by default): the log lists the label diff for Relativist.
- Re-run with `apply=true`: `gh label list -R andrade-filipe/relativist` shows all 10 labels.

**2. Issue forms and spec template (U2, S1)**
- `.github/ISSUE_TEMPLATE/{task,bug,spike}.yml` (task and bug existed; add `spike.yml`: question, time box, exit criterion, assumptions to confirm).
- Add `SPEC_TEMPLATE.md` (≤ 1 page: intent, out of scope, when not to act, acceptance as commands, assumption register); link it from the task form's "spec source" field.
- Open one test issue per form in Relativist, check every section renders, close as `not planned`.

**3. `intake` gate (U3)**
- Make `.github`'s `intake.yml` callable (`on: workflow_call`), tests green.
- Relativist `.github/workflows/intake.yml`: thin caller pinned to a SHA, on `issues: [opened, edited, labeled]`, `permissions: issues: write`.
- Fixture: an issue with an open `- [ ]` assumption gets `needs-clarification` and loses `agent-ready`; fixing it swaps to `needs-triage`. Done = both transitions seen on two test issues.
- The `needs-clarification` label was the rule until 2026-12; it is retired.

**4. Projects "All" and "Relativist Roadmap" (U4)**
- Maintainer creates both in the UI (user-level).
- Idempotent `.github/scripts/project-schema.sh` (`gh project field-create`) creates Status, Horizon (Now/Next/Later/Someday), Week (iteration), Area, AI cost (number). Priority and Effort come from **issue fields**, not Project fields.
- Maintainer creates 7 views: Now, Agent queue, Needs me, Triage, By project, Stalled, Roadmap. `gh project field-list <n> --owner andrade-filipe` shows the schema.
