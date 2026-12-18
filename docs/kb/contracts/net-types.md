---
id: contract/net-types
type: contract
title: Core net types - Symbol, PortRef, arity, layout constants
aliases: [SPEC-02/R1, SPEC-02/R3, SPEC-02/R4]
modules: [relativist-core/src/net/types.rs]
verified_by:
  - relativist-core/src/net/types.rs::test_symbol_exhaustive_match
  - relativist-core/src/net/types.rs::test_port_id_valid_range
  - relativist-core/src/net/types.rs::test_portref_variant_discrimination
  - relativist-core/src/net/types.rs::test_arity
  - relativist-core/src/net/types.rs::test_ports_per_slot
  - relativist-core/src/net/types.rs::test_port_index
  - relativist-core/src/net/types.rs::test_disconnected_value
depends_on: [concept/net-model]
status: current
---

What the rest of the system relies on (the Rust definitions are authoritative for the rest):

- `Symbol` has exactly three variants, `Con`, `Dup`, `Era` (Lafont's gamma, delta, epsilon); several tables
  are indexed by `symbol as usize` and by their discriminants `0, 1, 2` ([[contract/rule-dispatch]]). Adding a
  symbol means a new dispatch row and column and new rules.
- Arity (auxiliary ports) is 2 for `Con`/`Dup`, 0 for `Era`; total ports is arity + 1. Port 0 is principal,
  1 and 2 auxiliary (`PortId = u8`, range 0..=2).
- `PortRef` is `AgentPort(AgentId, PortId)` or `FreePort(u32)`. The `FreePort` variant is overloaded (interface
  port or partition border marker); see [[concept/freeport-and-border]].
- `PORTS_PER_SLOT = 3` and `port_index(id, p) = id * 3 + p` are the only way to address the port array.
- **Port array length.** `ports.len() == agents.len() * 3`: `create_agent`, `Net::union` and the sparse-to-dense conversion
  grow the arena and the port array together, so every arena slot, live or free, owns exactly three port slots (`Net::new` and
  `with_capacity` start both at length 0; capacity is not length). Readers do not rely on it: `get_target` treats an index past the
  end as `DISCONNECTED`. The tests only assert `>=`.
- `DISCONNECTED = FreePort(u32::MAX)` is a sentinel, never a real free port ([[concept/net-model]]).

```text
Con(7).port 1  ->  AgentPort(7, 1)  ->  ports[7*3 + 1]
```
