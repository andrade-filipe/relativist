---
id: decision/hybrid-coordinator
type: decision
title: "The coordinator may reduce one partition itself"
aliases: [SPEC-20/R1, SPEC-20/R2, SPEC-20/R2a, SPEC-20/R3, SPEC-20/R3a, SPEC-20/R3b, SPEC-20/R3c, SPEC-20/R4, SPEC-20/R4-v1, SPEC-20/R4-delta, SPEC-20/R4-delta-self-symmetry, SPEC-20/R5, SPEC-20/R5a, SPEC-20/R6, SPEC-20/R7, SPEC-20/R7a, SPEC-20/R15, SPEC-20/R27, SPEC-20/R38b, SPEC-20/R39, SPEC-20/R39-G1-v1]
modules: [relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/self_worker.rs, relativist-core/src/merge/types.rs]
verified_by:
  - relativist-core/src/merge/types.rs::grid_config_derived_elastic_join
depends_on: [concept/grid-cycle, contract/mid-run-membership]
status: current
---

**What runs today:** `coordinator --hybrid`, in full-merge mode. **Not built:** hybrid in delta mode, the initial-wait fallback, and the
designed event loop that reacts to joins and leaves while the coordinator's own partition reduces.

**Context.** A coordinator that only orchestrates leaves its machine idle while workers reduce, and one machine alone cannot run.

**Options.** (a) Reduce the extra partition in a special code path. (b) Run an in-process worker that speaks the same messages over an
in-memory channel.

**Outcome.** (b), so the merge and the border rules need no special case and G1 rests on the same argument as before, with one more
partition. It reduces on a blocking thread (`tokio::task::spawn_blocking`), so a long reduction does not hold the async loop that
talks to the remote workers. It is opt-in, to keep the earlier benchmark baseline comparable.

- `--workers` counts all executors: with `--hybrid -w 3` the coordinator waits for 2 remote workers. Its partition is the first;
  its `WorkerId` is 0 and remote ids start at 1. Tools must recognise it by `is_coordinator_self`, not by id 0 (which is the first
  remote worker without `--hybrid`).
- Its failure is fatal: there is nothing to fall back to.
- `--hybrid` also turns mid-run joining on, so **every round pays at least the 50 ms join window**. Mind this when timing runs.
- **Solo mode:** with no remote worker left (or `-w 1`), it reduces the whole net without splitting, in batches of `--solo-budget`
  (10 000) interactions so that it can look for workers joining between batches (running
  to completion at once would leave them waiting); a batch that has started always runs to its end. A
  connection found then is queued but never admitted: the loop runs to the end. The designed switch back to a grid is not built.
- `--initial-wait-timeout` (30 s) has no effect: if the expected workers do not arrive within the normal connect timeout
  (120 s), the run fails.

gap: no test drives the solo loop of the real coordinator.
