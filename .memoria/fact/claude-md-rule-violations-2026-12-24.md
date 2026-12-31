---
type: fact
description: "Production code then had 3 direction breaks, 23 `.unwrap()`, 1 `unsafe` without SAFETY and 115 print macros in `relativist-core`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L120-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:05Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Paths are under `relativist-core/src/`.

| Rule | In production code | Where |
|---|---|---|
| 11, dependency direction | 3 | `partition/helpers.rs:7` imports `crate::merge::GridConfig`; `net/core.rs:921` and `:933` call `crate::protocol::bincode_v2` |
| 12, async, tokio, I/O | 0 | clock: 15 `Instant::now()` in `merge/grid.rs` |
| 13, `.unwrap()` | 23 | bench 14, reduction 5, net 2, partition 1, protocol 1 |
| 13, wider reading in `CODING_STANDARDS.md` | about 22 `.expect(` and 16 `panic!` (a second script: 21 and 15) | expect: partition 7, encoding 5, merge 4, worker 3, others 3. panic: merge 9, partition 4, others 3 |
| 14, `unsafe` without `SAFETY` | 1 of 3 blocks | `bench/memory_probe.rs:212` |
| 15, print macros in `relativist-core` | 115 (110 `println!`, 1 `print!`, 4 `eprintln!`) | `commands.rs` 87, `io/mod.rs` 17, `bench/validate.rs` 11 |
| 16, `anyhow` | 0 | - |
| 18, some of the six derives missing | 151 of 182 public structs and enums | 28 do not derive `Debug`; 3 of those write it by hand |
| 19, bare-integer IDs | 5 aliases | `AgentId`, `PortId` (`net/types.rs:11`, `:18`), `WorkerId` (`partition/types.rs:11`), `TimerId` (`coordinator.rs:26`), `CommutationId` (`merge/border_resolver.rs:292`) |
