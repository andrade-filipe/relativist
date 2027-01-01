---
type: rule
description: "Verify G1 on every benchmark execution, warmups included; any failure means stop, fix, re-run all tests and restart the campaign from scratch, with no acceptable failure rate."
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L467-L590" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Check on every execution: `reduce_all(net) ~= extract_result(run_grid(net, n))`, where `~=` is graph isomorphism (`nets_isomorphic`, SPEC-08).

A G1 failure is a correctness bug in the reduction engine, partitioning, merge or wire protocol. Stop immediately, debug, fix, re-run all tests and restart the whole campaign.

Pitfall: `bench` halts on a failed measured repetition (`bench/suite.rs`), but discards warmup results without verifying them.
