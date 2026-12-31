---
type: fact
description: "Theory lives in `theory/interaction-combinators`, `theory/invariants` and `theory-bridge`; architecture in `architecture/overview` and `architecture/modules`."
sources: [{ resource: "90037db:docs/README.md#L12-L55" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Doc (under `docs/`) | Covers | Keywords |
|---|---|---|
| `theory/interaction-combinators` | Lafont's 3 symbols, 6 interaction rules, strong confluence | interaction combinators, CON, DUP, ERA, rules, redex, confluence, normal form |
| `theory/invariants` | correctness contract: T / D / I layers + global G1 | invariant, T1–T7, D1–D6, I1–I5, G1, fundamental property, determinism |
| `theory-bridge` | index of the TCC arguments, discussions and references the specs cite | theory bridge, ARG-001, confluence, citations |
| `architecture/overview` | BSP model, pure-core/async-infra layering, dependency direction, FSMs | architecture, BSP, layer, dependency direction, coordinator, worker, FSM |
| `architecture/modules` | every module and subcommand mapped to spec, doc and key API (code↔doc bridge) | module, code map, net, reduction, partition, merge, protocol, subcommand |
