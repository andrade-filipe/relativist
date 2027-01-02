---
id: decision/runtime-state-machines
type: decision
title: "State machines and error classes: a model beside the runtime"
aliases: [SPEC-13/R15, SPEC-13/R18, SPEC-13/R19, SPEC-13/R20, SPEC-13/R21, SPEC-13/R22, SPEC-13/R23, SPEC-13/R23a, SPEC-13/R23b, SPEC-13/R23c, SPEC-13/R23d, SPEC-13/R24, SPEC-13/R25, SPEC-13/R26, SPEC-13/R32, SPEC-13/R33]
modules: [relativist-core/src/coordinator.rs, relativist-core/src/worker.rs, relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs, relativist-core/src/error.rs]
verified_by: []
depends_on: [decision/bsp-star-topology]
status: current
---

**What runs today:** the TCP loops in `protocol/coordinator.rs` and `protocol/worker.rs`, written as ordinary async code.
**What does not:** they are not driven by the state machines in `coordinator.rs` and `worker.rs` (including the pull-dispatch states),
which only tests exercise. A transition added there changes no behaviour.

**Context.** Protocol logic should be testable without tokio, and visible in logs.

**Options.** (a) A typestate encoding: compile-time safety, but hard to log, serialize and hold in one field. (b) Enum states and a
pure `transition(state, event) -> actions`, where one executor performs the actions, so side effects live in a single place and not
spread over the transition logic.

**Outcome.** (b) was chosen and written. The design also asked for errors classed as transient (retry, re-dispatch) or fatal; no such
classification exists, and a worker lost during a run aborts it. Errors are `thiserror` enums per area, not `anyhow`, because a
caller must be able to match on what failed.

The pull-dispatch states are gated so that push mode is unchanged and needs no `NoMoreWork` handling (backward compatibility). The
design keeps the barrier in pull mode: nothing is merged until every worker got `NoMoreWork` and returned its final result, so the run is
one logical BSP round and termination and G1 hold as in push mode.

Also designed and not built: the worker was to reduce on a blocking thread. It calls `reduce_all` on its async task, so it serves
nothing else while it reduces ([[contract/worker-daemon]]).
