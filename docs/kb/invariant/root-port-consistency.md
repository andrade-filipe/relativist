---
id: invariant/root-port-consistency
type: invariant
title: Root port consistency
aliases: [SPEC-01/I7, SPEC-02/R6a, SPEC-02/R18a]
modules: [relativist-core/src/net/debug.rs, relativist-core/src/net/core.rs]
verified_by:
  - relativist-core/src/net/debug.rs::test_valid_net_with_root
  - relativist-core/src/net/debug.rs::test_root_freeport_panics
  - relativist-core/src/net/debug.rs::test_root_non_principal_panics
  - relativist-core/src/net/debug.rs::test_root_dead_agent_panics
  - relativist-core/src/net/debug.rs::test_root_port_not_disconnected_panics
  - relativist-core/src/net/core.rs::test_net_serde_preserves_root
depends_on: [concept/net-model, decision/explicit-root-field, invariant/port-linearity]
status: current
---

**Statement.** `net.root` is either `None` (e.g. a partition sub-net) or `Some(AgentPort(id, 0))` where `id` is a live
agent; that agent's principal-port slot is `DISCONNECTED` (the external observer is the other end of that wire, so the port
is not also wired internally). `root` is **never** a `FreePort`, and never an auxiliary port.

**Why it matters.** Result extraction (`decode_*`) follows `root -> agent -> auxiliary ports`. A dangling root or a root
that is also wired internally gives two meanings to one port and makes decoding panic or return garbage. This is
the single permanent exception to [[invariant/port-linearity]], and only for that one slot.

**Behaviour to remember.** `root` is set once at construction and is **not** updated by `connect`, `disconnect` or any
rule. If an encoding ever lets the root agent take part in a redex, the encoder or engine must move `net.root`
explicitly. Church arithmetic nets never consume the root agent.

**How it is checked.** `Net::assert_root_consistent` (debug, in `assert_all_invariants`).
