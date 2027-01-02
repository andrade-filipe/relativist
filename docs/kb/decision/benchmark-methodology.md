---
id: decision/benchmark-methodology
type: decision
title: How a benchmark number is taken and compared
aliases: [SPEC-09/R7, SPEC-09/R21, SPEC-09/R22, SPEC-09/R24, SPEC-09/R27, SPEC-09/R30, SPEC-09/R31, SPEC-09/R32, SPEC-09/R32a, SPEC-09/R34, SPEC-09/R35, SPEC-09/R43, SPEC-09/R44, SPEC-09/R45, SPEC-09/R46]
modules: [relativist-core/src/bench/suite.rs, relativist-core/src/bench/stats.rs]
verified_by: []
depends_on: [concept/benchmark-metrics, invariant/every-datapoint-correct]
status: current
---

**Context.** The prototype ran each scenario once, did not treat throughput as a primary figure and had only about 110 datapoints; single timings mix in the
OS, caches and the network.

**Outcome.**
- Warmup runs discarded (2), then at least 5 timed repetitions; 10 for published tables (enough for a bootstrap interval on the
  median), 30 for parametric intervals. The **median** is the primary figure because timings are right-skewed. A coefficient of
  variation (standard deviation / mean) of the wall time above 10% marks the configuration as noisy: the validator gives a warning
  (`W1`), not a failure.
- Monotonic `Instant` for distributed runs; `criterion` only for micro-benchmarks of the local engine.
- MIPS is mandatory: it compares across sizes, falls when communication eats throughput, and is what HVM reports. Efficiency goes beside speedup because 4x on 8
  workers still wastes half of them.
- Break-even is **measured**, not predicted: the estimates (500-1000 redexes per worker for the prototype, 5,000-10,000 here) were
  guesses that depend on latency and per-interaction cost.
- Against the Haskell prototype compare **trends only** (speedup, overhead, border ratio, correctness), never absolute time. Its
  super-linear speedup came from a quadratic redex search; with an incremental queue it should disappear, which is not a regression.
- Loopback understates latency and bandwidth limits, so a break-even from one host is optimistic; real machines are required for the
  distributed claim.
- At least 5 sizes per benchmark and 1, 2, 4 and 8 workers. To compare with the prototype, include its sizes: EP annihilation 100 to
  10,000, dual tree depth 8 to 14, CON-DUP expansion 50, 100, 1,000, tree sum 16, 64, 256. The campaign on a real LAN (4 and 8
  machines) is still pending.
- One CSV holds one configuration of recycle policy and representation, and non-eager paths go to separate files, so provenance
  does not mix.
