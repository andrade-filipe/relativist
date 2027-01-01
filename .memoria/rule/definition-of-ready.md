---
type: rule
description: "Partly out of date, open the note: An issue is ready only with type and priority, effort ≤ 5, a command with expected output, written scope, no open assumption and no open blocker."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L202-L225" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:35Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The default branch is now develop, so the intake workflow no longer has to reach main to be live (docs/MAINTAINER-GITHUB-SETUP.md §4.4).

- type and priority set;
- autonomy ≠ never;
- effort ≤ 5 (else split);
- acceptance has a command and its expected output;
- scope and out-of-scope written;
- **no open assumption**;
- no open `blocked by`.

Check: the design assigns it to the gate of U3/A2. The U3 part exists as `.github/workflows/intake.yml`, a thin caller of the shared workflow in `andrade-filipe/.github`. Per its header it checks only two things: the assumptions section (no open `- [ ]`, not empty) and the acceptance section (present, except in spikes, and with a code block). It does not check type, priority, autonomy, effort, scope or blockers. GitHub runs `issues` workflows from the default branch, so it is live only once it reaches `main`.
