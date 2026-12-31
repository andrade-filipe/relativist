---
type: fact
description: "Relativist is a distributed Interaction Combinator reducer in Rust (Lafont's 3 symbols, 6 rules, BSP over TCP); v1 implements SPEC-00..16 and v2 adds SPEC-17..27."
sources: [{ resource: "90037db:CLAUDE.md#L1-L58" }, { resource: "90037db:docs/guides/v2-features.md#L87-L104" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Relativist is a distributed Interaction Combinator reducer for Grid Computing, written in Rust. It implements Lafont's 3 symbols and 6 interaction rules with BSP (Bulk Synchronous Parallel) reduction across networked workers via TCP.
- Repository: github.com/andrade-filipe/relativist. Part of the TCC "Interaction Combinators for Grid Computing" (UNIT, 2026).
- 28 specs, SPEC-00 to SPEC-27, in `docs/specs/`. v2's additions: transport abstraction, wire format v2, delta protocol, elastic grid, streaming, arena, compact memory, WAN, recipe generation, GUI, encoder API.
- Module to spec: `net/` 02, `reduction/` 03, `partition/` 04, `merge/` 05, `protocol/` 06, `config.rs` (CLI, NodeConfig) 07, `bench/` 09, `security/` 10, `observability/` 11, `io/` 12, `encoding/` 14 and 27 (Horner is the example codec). The module structure itself is SPEC-13.
- `security/` and `observability/` are feature-gated.
- Planned next, per the v2 features guide (see `docs/roadmap.md`): Phase 3 LAN, break-even, topology-aware Fennel, WAN. Internals are in `docs/architecture/overview.md`.
