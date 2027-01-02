---
id: decision/lazy-free-port-index
type: decision
title: Rebuild the FreePort index by scanning, not by callbacks
aliases: [SPEC-05/R21, SPEC-05/R23]
modules: [relativist-core/src/merge/helpers.rs]
verified_by: []
depends_on: [concept/freeport-and-border]
status: current
---

**Context.** Local reduction changes what each border sentinel is connected to.

**Options.** (a) The engine notifies an index on every write that touches a `FreePort`. (b) Scan the port array once after reduction.

**Outcome.** (b): O(live agents) per partition, small next to reduction and serialization, one scan to get right instead of several
callbacks, and the engine stays unaware of partitioning. Move to (a) only if a benchmark shows the scan matters; the merge
interface would not change.
