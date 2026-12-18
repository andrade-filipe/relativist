---
id: decision/explicit-root-field
type: decision
title: Root is an explicit Option field, not a FreePort convention
aliases: []
modules: [relativist-core/src/net/core.rs]
verified_by: []
depends_on: [invariant/root-port-consistency]
status: current
---

**Context.** The prototype used a free port as the net's external interface, which is clean in theory. In the distributed
setting `FreePort` is overloaded with partition-boundary markers, so a root encoded as `FreePort(0)` is ambiguous with a border.

**Options.** (1) `FreePort(0)` as root. (2) An HVM2-style dedicated root sentinel. (3) `root: Option<PortRef>` on `Net`.

**Outcome.** Option 3 (prior art: HVM2's dedicated `ROOT` sentinel, which serves the same purpose as this field): self-documenting, and `None` is natural for partition sub-nets that have no output. It is constrained to
`None` or `Some(AgentPort(id, 0))` ([[invariant/root-port-consistency]]). Known inconsistency: the text DSL parser (`parse_ic`, `io/text_dsl.rs`) still accepts `root free(0)` and
returns a net whose root is a `FreePort`; `assert_root_consistent` would reject such a net. The code, not the retired text that
allowed `FreePort` roots, is authoritative: such nets are not valid inputs to reduction until the parser rejects or converts them.
