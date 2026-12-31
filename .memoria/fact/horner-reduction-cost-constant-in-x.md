---
type: fact
description: "For p(x)=c0+x, the Horner codec's net grows linearly with x (323 agents at x=50, 20107 at x=10000) but reduction stays at 11 interactions. All of these are sequential runs: compute --codec ignores --workers."
sources: [{ resource: "90037db:docs/demos/horner-g1-demonstration.md#L131-L218" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Evaluating the polynomial is cheap relative to the size of the Church-numeral representation.

| Input `coeffs`, `x` | Workers | Agents / redexes | Interactions | MIPS | `value` / `bit_length` |
|---|---|---|---|---|---|
| `[100,1]`, 50 | sequential (demo 4) | 323 / 2 | 11 | 2.00 | 150 / 8 |
| `[100,1]`, 50 | 8 requested, ignored (demo 5) | 323 / 2 | 11 | 2.04 | 150 / 8 |
| `[42,1]`, 10000 | 4 requested, ignored (demo 6, supported scale limit) | 20107 / 2 | 11 | 1.53 | 10042 / 14 |

All three report 0.00s. The demo gives the agent count at x=50 as 323 ~ 2*(50+100) + offset.

The demo page presents demos 5 and 6 as distributed over 8 and 4 workers. In the code, `compute --codec` accepts `--workers` but silently ignores it and always reduces sequentially with `reduce_all` (`relativist-core/src/commands.rs:645-678`, `:853-854`). So demo 4 == demo 5 is not evidence for G1. The in-process distributed check of Horner is `relativist-core/tests/horner_distributed_g1.rs`, which calls `run_grid`.

Command form (`--workers` has no effect here):

```bash
relativist compute --codec horner --input '{"coeffs":[100,1],"x":50}' --workers 8
```
