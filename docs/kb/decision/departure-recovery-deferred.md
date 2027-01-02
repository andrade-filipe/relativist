---
id: decision/departure-recovery-deferred
type: decision
title: "Recovering a departed worker's partition: designed, not built"
aliases: [SPEC-20/R0a, SPEC-20/R0b, SPEC-20/R23, SPEC-20/R23a, SPEC-20/R23b, SPEC-20/R23b-v1, SPEC-20/R23b-delta, SPEC-20/R23c, SPEC-20/R23c-v1, SPEC-20/R23c-delta, SPEC-20/R23d, SPEC-20/R24, SPEC-20/R24a, SPEC-20/R24b, SPEC-20/R24c, SPEC-20/R24d, SPEC-20/R25, SPEC-20/R26, SPEC-20/R26a, SPEC-20/R29, SPEC-20/R29a, SPEC-20/R30, SPEC-20/R31, SPEC-20/R32, SPEC-20/R39-G1-elastic-departure, SPEC-20/R39-G1-delta]
modules: [relativist-core/src/protocol/retained.rs, relativist-core/src/protocol/coordinator.rs]
verified_by: []
depends_on: [contract/mid-run-membership, invariant/strong-confluence, invariant/border-redex-completeness]
status: current
---

**State.** Not built. The coordinator can keep copies of dispatched partitions and notices departures; the code that re-used them
failed review and was removed, and is deferred to version 2.1. Nothing is re-dispatched.

**Context.** Confluence suggests a lost partition can simply be reduced again by someone else.

**Options.** (a) Merge the saved copy into the current round. (b) Hold it and re-split it together with the merged net at the next
round boundary, with fresh agent and border ids. (a) is allowed only while no survivor has reduced.

**Outcome.** (b). **A saved copy must never be merged directly with partitions that went on reducing differently.** The copy and the
survivors are two partial traces of one net, and confluence about reordering steps within one trace does not cover that; the design
relied on a separate argument for mixed traces (ARG-006, `docs/theory-bridge.md`). Some interactions may then run twice. Shortcuts
for delta mode rest on a further argument (delta border completeness) and would start with the conservative copy from the first
dispatch.

**What would be kept.** Two copies per worker: its last returned result, preferred because less work is redone, and its first
dispatch, for a worker lost before returning anything. Several departures in one round are handled by one re-split. If all remote
workers leave, a hybrid coordinator goes on alone and a plain one fails. Retention follows `--elastic-departure`, so that only runs
that want recovery pay the memory, and turning retention off forbids departure. Its bound is set by the workers present now (at
most two partition-sized copies each), not by all that ever joined, which would grow without limit under churn. Disk checkpoints
were deferred.
