---
id: invariant/port-linearity
type: invariant
title: Port linearity and bidirectional port array
aliases: [SPEC-01/T1, SPEC-01/I1, SPEC-02/R18, SPEC-02/R18b, SPEC-02/R20]
modules: [relativist-core/src/net/, relativist-core/src/reduction/]
verified_by:
  - relativist-core/src/net/debug.rs::test_adjacency_inconsistent_panics
  - relativist-core/src/net/debug.rs::test_disconnected_non_root_panics
  - relativist-core/src/net/debug.rs::test_cross_port_self_loop_passes
  - relativist-core/src/net/core.rs::test_connect_bidirectional
  - relativist-core/src/net/core.rs::test_connect_intra_agent
  - relativist-core/src/net/core.rs::test_connect_self_loop_panics
  - relativist-core/src/net/core.rs::test_disconnect_both_sides
depends_on: [concept/net-model]
status: current
---

**Statement.** Every port of every live agent (indices `0..=arity`) is connected to exactly one *other* port,
and the connection is symmetric: `ports[p] == q` implies `ports[q] == p` (T1 is the theory statement; I1 is its
port-array form). No dangling ports, no fan-out, no port wired to itself.

**Exceptions that are part of the invariant.** (1) Two *different* ports of one agent may be wired together
(`p1 - p2`); Church(0) is built on it. A port wired to *itself* is invalid ("exactly one other port" means a
different `(AgentId, PortId)`). (2) The root agent's principal port may stay `DISCONNECTED`
([[invariant/root-port-consistency]]). (3) A `FreePort` end has no slot, so symmetry is waived for it
([[concept/freeport-and-border]]). Any other `DISCONNECTED` on a live agent's port after a rule completes is a violation.

**Why it matters.** Linearity is what makes interactions local and strong confluence true ([[invariant/strong-confluence]]);
a dangling or shared port makes the consuming rule undefined or lets one reduction corrupt another.

**How it is checked.** `Net::assert_adjacency_consistent` (debug builds only) walks all live agents; it runs after
every `reduce_step` and after merge. It is **not** run after a partition is built, nor after each individual
`create_agent`/`connect`/`remove_agent`, so mid-rule states are unchecked by design (the old spec asked for
per-operation checks; the code does not do that). In release builds nothing is checked.

gap: no test drives the T1 check through a *rule* that wrongly leaves a port dangling; coverage is the debug
assertions firing in the reduction tests plus the unit tests above.
