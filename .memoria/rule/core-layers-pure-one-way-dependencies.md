---
type: rule
description: "net, reduction, partition and merge must stay pure (no async, tokio or I/O), and dependencies must only go net <- reduction <- partition <- merge <- protocol <- coordinator/worker; partition and net have known exceptions today."
sources: [{ resource: "90037db:CLAUDE.md#L1-L58" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:36Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:23:36Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The core layer (`net/`, `reduction/`, `partition/`, `merge/`) MUST stay pure: no async, no tokio, no I/O. Async and tokio start at `protocol/`.

The dependency direction is inviolable as a rule: `net` <- `reduction` <- `partition` <- `merge` <- `protocol` <- coordinator/worker.

Production code that breaks the direction today (develop, 2026-12-26):

- `relativist-core/src/partition/helpers.rs:7` has `use crate::merge::GridConfig`, used by the non-test function `compute_round_id_ranges` (line 82), so `partition` depends on `merge`.
- `relativist-core/src/net/core.rs:921` and `:933` (`Net::to_bytes`, `Net::from_bytes`) call `crate::protocol::bincode_v2`, so `net` depends on `protocol`.

For this reason `.semgrep/core.yml` blocks on purity in all four folders, but on direction only for `reduction/` and `protocol/`.
