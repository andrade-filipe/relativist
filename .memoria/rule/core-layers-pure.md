---
type: rule
description: "net/reduction/partition/merge must have no async, tokio or I/O, and a lower layer must never import a higher one; partition and net still break the import rule today."
sources: [{ resource: "90037db:CODING_STANDARDS.md#L1-L56" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:36Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:23:36Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`net/`, `reduction/`, `partition/`, `merge/` must contain no async, no tokio, no I/O. Networking and orchestration live above them. The direction is inviolable as a rule:

```
net <- reduction <- partition <- merge <- protocol <- coordinator/worker
```

If you want `net` to know about TCP, the design is wrong: push the dependency upward.

The code does not fully follow the direction yet (develop, 2026-12-26): `relativist-core/src/partition/helpers.rs:7` has a non-test `use crate::merge::GridConfig` (used at line 82), and `relativist-core/src/net/core.rs:921` and `:933` call `crate::protocol::bincode_v2`.
