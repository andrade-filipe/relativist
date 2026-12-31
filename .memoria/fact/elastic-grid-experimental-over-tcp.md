---
type: fact
description: "Elastic grid is experimental and has no locked benchmarks; hybrid and join run only in the networked coordinator, departure is detected but not recovered, `local --hybrid` exercises none of it, and --checkpoint-partitions is only a placeholder."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L52-L70" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:14Z" }
---
Three independent capabilities:
- **Hybrid:** coordinator also runs an in-process worker (`WorkerId 0`, `ChannelTransport`), `K_eff = K+1` slots. With no remote workers connected, it enters `SoloReducing` (`reduce_n` batches of `--solo-budget`, polling for joins). The design enters it once `--initial-wait-timeout` passes, but no coordinator code reads that value yet.
- **Join:** between `merge` and the next `partition`, pending connections are drained in the join window.
- **Departure:** the design redispatches the retained partition (`retained_last_acked`, else `retained_initial`) to survivors on `LeaveRequest` or silence past timeout. This is not implemented: with `--elastic-departure`, `protocol/coordinator.rs` warns, detects the departed worker, releases its retained state and drops it from the active set, with no partition reclaim. Full reclaim is deferred to v2.1.

Use for a single machine (reclaims the coordinator core) or an intermittent/heterogeneous pool. Do not count on it for resilience yet: a departed worker's partition is not recovered. Skip for a fixed pre-sized mesh: added FSM states (`SoloReducing`, `Departing`, `Joining`) with no gain.

In the design, recoverability rests on strong confluence (T4) + ARG-006: CLOSED for v1 mode, CONDITIONAL in delta mode (relies on `RecyclePolicy::DisableUnderDelta` as conservative fallback).

Flags (off unless stated): `--hybrid` (auto-enables `--elastic-join`), `--elastic-join`, `--elastic-departure` (auto-enables `--retain-partitions`), `--retain-partitions`, `--checkpoint-partitions` (parsed only; disk persistence in backlog), `--initial-wait-timeout` 30 s (hybrid only; stored, not read), `--join-window-min-ms`/`--join-window-max-ms` 50/500, `--solo-budget` 10000 (`u32::MAX` disables polling).

- Flags parse and reach `GridConfig`. `local --hybrid` does not exercise the elastic transitions: `run_local_command` calls `run_grid_entry`, and `merge/grid.rs` has no hybrid, join, departure or `SoloReducing` handling. To try hybrid or join, run the `coordinator` command.
- The guide of 2026-06-26 says real-TCP coverage (catastrophic mid-round departure, M5-scale recovery) exists in tests only. There is no recovery path to cover: `tests/elastic_phase_d_option_a.rs` pins the detection-only behaviour.
- `delta_mode`/`strict_bsp` are immutable per run (R0c). WAN split-brain is out of scope (deferred to SPEC-24). Default stays the v1 static mesh.
