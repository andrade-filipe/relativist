---
id: decision/lean-default-build
type: decision
title: "Nothing optional in the default build"
aliases: [SPEC-13/R9, SPEC-13/R11, SPEC-13/R12, SPEC-13/R14, SPEC-13/R37, SPEC-13/R38, SPEC-13/R39]
modules: [relativist-core/Cargo.toml, relativist-cli/Cargo.toml]
verified_by: []
depends_on: [decision/core-infrastructure-split]
status: current
---

**Context.** Encryption, metrics and zero-copy archives pull large dependency trees that most runs do not use.

**Options.** Enable them all, or put each behind a Cargo feature.

**Outcome.** `default = []`. A plain build reduces nets over TCP with token authentication and structured logs. `tls`, `metrics` and
`zero-copy` are opt-in; `full` is `tls` plus `metrics` and deliberately not `zero-copy`. Two rules for new dependencies: build on
primitives rather than frameworks, and a crate enters `Cargo.toml` together with the code that uses it. For that reason the planned
OpenTelemetry feature and `tokio-rustls` are not declared. The `tls` feature does not yet encrypt anything
([[decision/wan-deployment-not-built]]).
