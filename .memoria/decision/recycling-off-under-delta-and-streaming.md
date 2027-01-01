---
type: decision
description: "By design, freed AgentIds are not recycled while delta mode or streaming is active (default disable-under-delta), because reuse of an id the coordinator still references would break G1; the gate exists but only tests arm it today."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L87-L104" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:17Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

AgentId recycling safety (SPEC-22).

Each `Net` has a `free_list: Vec<AgentId>`: `remove_agent` pushes the freed id, and `create_agent` pops it (LIFO, for temporal locality) before growing `next_id`.

- Invariant R7: an id on the free-list must not be referenced by any `PortRef::AgentPort`, or recycling breaks pointers.
- Under delta mode or streaming, as designed, the coordinator holds long-lived `AgentId` references (BorderGraph / border_map), so recycling a still-referenced id breaks G1. SPEC-21 §3.8 A6 generalised the R10b/c trigger to `delta_mode || streaming_active`.

In place now: `create_agent` (`net/core.rs`) skips the free-list under `disable-under-delta` only when `is_in_delta_round` or `streaming_active` is set on the net. Only tests set `is_in_delta_round` to true, and `streaming_active` is armed through `try_transition_with_net` (`worker.rs`), which only tests call. So production code does not suppress recycling today, whatever the policy says. The delta loop `run_grid_delta` is also called only by tests; whoever wires delta or streaming workers into production must arm these flags too.

`disable-under-delta` is the safe choice. The recycle policy matters mainly to benchmarks and experiments; typical users never touch these flags.

The two arena defaults together (`disable-under-delta` recycling, and `dense` with automatic fallback to sparse above the threshold) cover 100% of the locked v2 benchmarks: they preserve G1, avoid the D-011 regression and had zero crashes across the 32/32 distributed slots of the canonical baseline.
