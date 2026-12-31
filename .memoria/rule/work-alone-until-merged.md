---
type: rule
description: "An agent works alone until its change is merged. What a later commit can undo it decides and lists under \"Decided for you\"; only what cannot be undone, or the same failure three times, stops with the label `needs-owner`."
sources: [{ resource: "AGENTS.md" }, { resource: ".github/PULL_REQUEST_TEMPLATE.md" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:39:30Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:44:00Z" }
---
- proven-by: [check](../fonte/conferencia.md)

It takes the place of two rules of December 2026. In the `approval` lane, the maintainer said yes to a plan before the code. The other, to stop on a new assumption that changes a contract, was a draft and never came into force.

- **Cannot be undone:** a credential, money, real data, writing to people outside the repository, deleting what git does not hold, a version on crates.io. Write the question, the options and your recommendation, leave that part and finish the rest.
- **Can be undone,** even a wire or file format, a CLI flag or a claim in the docs: follow your recommendation and list it in the pull request.
- **The issue intake still asks first.** On an issue with an open `- [ ]` assumption, `.github/workflows/intake.yml` takes the label `agent-ready` off and puts `needs-clarification`.
