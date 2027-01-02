---
id: invariant/split-merge-identity
type: invariant
title: merge(split(net)) is the net
aliases: [SPEC-01/D1, SPEC-05/R10]
modules: [relativist-core/src/partition/, relativist-core/src/merge/core.rs]
verified_by:
  - relativist-core/src/merge/core.rs::test_split_merge_identity
  - relativist-core/src/merge/core.rs::test_split_merge_identity_three_workers
depends_on: [invariant/partition-conditions, invariant/border-ids, contract/merge]
status: current
---

**Statement.** With no reduction in between, splitting under any valid allocation and merging yields a net isomorphic to the original.

**Why it matters.** It separates two kinds of bug: if this holds, a wrong distributed result comes from reduction or border handling,
not from cutting and gluing. If it fails, workers reduce a different net.

**How it is checked.** Round trips on two and three workers comparing ports directly. They use nets with no active pair inside a
partition: `merge` expects reduced partitions (debug assertion) and discards their queues.

gap: only small hand-built nets; no property-based round trip over random nets and allocations.
