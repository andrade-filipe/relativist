---
type: rule
description: "net, reduction, partition and merge stay pure (no async, tokio, I/O, result-changing clock or unseeded randomness), depend one way, and must never make the result depend on order or worker count."
sources: [{ resource: "90037db:.coderabbit.yaml#L1-L114" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:04Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Paths: `relativist-core/src/{net,reduction,partition,merge}/**`.

- No async, tokio, I/O, or clock/unseeded randomness that changes the result (a clock that only feeds metrics is fine).
- Dependencies go one way: `net <- reduction <- partition <- merge <- protocol`. Flag any new import against it.
- Main property: a distributed run gives the same net as a sequential one, up to renaming of ids, in any order of reduction.
- Look for: results depending on order, hash iteration or number of workers; counters that stop matching the interactions done; border ids that can collide.
- Invariants are in `docs/theory/invariants.md` and `docs/kb/`: name the one a change puts at risk.
