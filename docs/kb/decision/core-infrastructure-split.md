---
id: decision/core-infrastructure-split
type: decision
title: "A pure core under an async shell"
aliases: [SPEC-13/R5, SPEC-13/R6, SPEC-13/R7, SPEC-13/R8, SPEC-13/R10, SPEC-13/R34]
modules: [relativist-core/src/lib.rs, relativist-cli/, Cargo.toml, .semgrep/core.yml]
verified_by: []
depends_on: [concept/grid-cycle]
status: current
---

**Context.** Reduction, partition and merge must be testable without a network or an async runtime, and could later be used alone.

**Options.** (a) One crate, layers kept by module rules. (b) A workspace of several crates, with compiler-enforced boundaries, at the
price of boilerplate and cross-crate refactoring for one developer.

**Outcome.** The design chose (a). The code has since split: `relativist-core` (library), `relativist-cli` (the only product binary,
`relativist`) and `xtask` (repository tooling, not built by default). **Core and infrastructure still share `relativist-core`**, and
tokio is one of its dependencies, so the compiler does not protect the core: `net`, `reduction`, `partition` and `merge` (and
`encoding`) are synchronous by rule, and `.semgrep/core.yml` fails CI on async, tokio or I/O in the first four. Dependencies are meant to
point from `protocol`, `coordinator` and `worker` down to the core, never back; a few imports still go up (`net` uses the codec in
`protocol`), and that file says which directions are not yet enforced.
