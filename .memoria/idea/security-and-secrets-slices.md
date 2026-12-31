---
type: idea
description: "SEC1–SEC3: Betterleaks secret scanning, private vulnerability reporting, cargo-fuzz on the network frame parser, and a non-root container."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L386-L411" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Betterleaks (gitleaks successor) in pre-commit and CI.
- `SECURITY.md` exists; add private vulnerability reporting.
- Fuzz the protocol frame parser with `cargo-fuzz`: it reads untrusted bytes from the network.
- Container runs as non-root (C6).

Slices SEC1–SEC3, all `agent` lane; done when the CI jobs are green and the fuzz target runs 10 minutes without a crash.
