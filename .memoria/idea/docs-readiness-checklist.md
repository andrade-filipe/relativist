---
type: idea
description: "A public repo's docs should answer what/how/help/status in about 30 s, name the license, and have CONTRIBUTING, an enforceable CoC, GOVERNANCE and install plus tutorial."
serve_quando: ["I am about to publish or relaunch a repo and fear newcomers will not understand, install or contribute."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/docs-readiness-reviewer.md#L27-L82" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Goal: find every gap that would make a first-time visitor bounce, a contributor give up, or a governance dispute go unresolved. Inspect the root and `docs/`.

README.md:
- Within ~30 s: (1) what it does and why useful, (2) how to start, (3) where to get help, (4) project status (REF-0202 `readme-four-question-structure`).
- States it is open source, names the exact license, links the source repo (REF-0201 `unambiguous-open-source-signaling`).
- Prerequisites, step-by-step install, a diagnostic confirming setup, one complete tutorial; incomplete areas honestly labeled (REF-0201 `launch-readiness-documentation`).

CONTRIBUTING.md (REF-0202 `contributing-file-scope-declaration`): bug reports, feature suggestions, environment setup and tests, accepted contribution types, maintainer contact.

CODE_OF_CONDUCT.md (REF-0202 `code-of-conduct-with-enforcement-plan`): a recognized standard (e.g. Contributor Covenant) plus who it applies to, when, and what actions follow violations.

GOVERNANCE.md or equivalent (REF-0202 `governance-document-role-process-declaration`): roles, how they are earned, decision model.

docs/: functional install guide and at least one tutorial, reachable from the README.
