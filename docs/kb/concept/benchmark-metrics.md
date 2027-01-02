---
id: concept/benchmark-metrics
type: concept
title: What the benchmark numbers mean
aliases: [SPEC-00/benchmark-metrics]
modules: [relativist-core/src/bench/]
verified_by: []
depends_on: [contract/grid-metrics]
status: current
---

They answer one question: when does distribution pay off?

- **MIPS:** interactions / wall-clock seconds / 10^6. Comparable across sizes; if it drops with more workers, overhead is eating it.
- **Speedup:** sequential time / distributed time, the baseline being `reduce_all` with no partitioning. **Efficiency:** speedup / workers.
- **Border ratio** (per round): border redexes / (local interactions + border redexes). A measure of partitioning quality.
- **Overhead ratio:** `1 - compute_time / elapsed`, the share of time not spent in local reduction.
- **Break-even point:** the smallest net at which speedup passes 1 for a mode and worker count; measured, not predicted.

Workload profiles, used to choose benchmarks and to read their results: **A**, independent redexes, one round, no borders if no pair is split (EP
annihilation); **B**, expansion by CON-DUP (Church multiplication then collapses, the CON-DUP pairs do not), emergent border redexes and, in strict mode, several rounds (CON-DUP expansion, Church
multiplication); **C**, level-by-level dependency, many strict-mode rounds and little parallelism (dual tree). A and B are where a gain is
plausible; C is the stress case.
