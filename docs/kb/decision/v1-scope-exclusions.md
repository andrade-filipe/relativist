---
id: decision/v1-scope-exclusions
type: decision
title: "What version 1 deliberately left out"
aliases: [SPEC-13/R49]
modules: [relativist-core/src/protocol/, relativist-core/src/security/]
verified_by: []
depends_on: [decision/bsp-star-topology]
status: current
---

**Context.** A research prototype by one developer, whose question was whether distributed reduction is correct.

**Outcome.** Excluded, each for its reason:

- work stealing: incompatible with the barrier; parallelism inside a worker: sequential per-worker reduction is enough;
- worker-to-worker messages, actor frameworks: the star and BSP need neither;
- consensus (Raft, Paxos) and coordinator high availability: one coordinator decides everything, a known single point of failure;
- Byzantine fault tolerance: redundant computation is not justified for the prototype, so workers are trusted;
- mutual TLS and token rotation: server TLS plus a per-run token was judged enough;
- full deterministic simulation testing: integration effort out of proportion.

A multi-crate workspace was also excluded and has since happened ([[decision/core-infrastructure-split]]). The other items remain
unbuilt; today's candidates are in `docs/roadmap.md`.
