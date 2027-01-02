---
status: accepted
date: 2026-04-17
decision-makers: spec review agent named in the source; merged by the maintainer (Filipe Andrade)
---

# The delta coordinator resolves borders from a cached copy of each partition

## Context and Problem Statement

In delta mode the coordinator resolves border redexes and needs the symbol and ports of both agents. SPEC-19
R13 words this as the coordinator requesting the two agents from their workers.

## Considered Options

1. Keep a read-only copy of each worker's partition, updated from the `RoundResult` reports.
2. Request the agents from the workers for each border redex.
3. Have workers ship the border-adjacent agents with every `RoundResult` that reports border activity.

## Decision Outcome

Option 1. The coordinator already holds every partition when it sends `InitialPartition`, so keeping it adds no
wire traffic. Option 2 adds a round trip per border redex and a new message pair; option 3 sends agents the
coordinator mostly does not need, with no bound on highly connected nets. `resolve_border_redex`
takes `&[Partition]` and does not mutate it; `merge/grid.rs` maintains the cache.

### Consequences

- No agent-request message exists in the protocol.
- The coordinator pays the memory of all partitions.
- The cache follows the workers in border deltas, resolved borders and the local reconnections of those borders. It
  does not receive the agents minted by workers, nor the wires and reconnections that come from promoting their
  borders: those agents exist only in the worker arenas (notes in `run_grid_delta`, `merge/grid.rs`).
- An agent that is missing from the cache when a border is resolved panics.
- This holds for the delta loop in `merge/grid.rs`, which no command runs yet
  (`.memoria/decision/delta-mode-stays-opt-in.md`).

Source: `docs/_archive/spec-reviews/archive/SPEC-19-section-3.3-2.26B-design-choices-2026-04-17.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
