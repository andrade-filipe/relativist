---
type: fact
description: "For p(x)=c0+x, the Horner codec's net grows linearly with x (323 agents at x=50, 20107 at x=10000) but reduction stays at 11 interactions."
sources: [{ resource: "428c707:docs/demos/horner-g1-demonstration.md#L133-L197" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T20:22:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T20:23:23Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Evaluating the polynomial is cheap relative to the size of the Church-numeral representation.

| Input `coeffs`, `x` | Workers | Agents / redexes | Interactions | MIPS | `value` / `bit_length` |
|---|---|---|---|---|---|
| `[100,1]`, 50 | sequential (demo 4) | 323 / 2 | 11 | 2.00 | 150 / 8 |
| `[100,1]`, 50 | 8, in-process grid (demo 5) | 323 / 2 | 11 | 2.04 | 150 / 8 |
| `[42,1]`, 10000 | 4, in-process grid (demo 6, supported scale limit) | 20107 / 2 | 11 | 1.53 | 10042 / 14 |

All three report 0.00s. The demo gives the agent count at x=50 as 323 ~ 2*(50+100) + offset.

The MIPS were measured before #134, when `--codec` ignored `--workers` and reduced sequentially. That pull request ran demos 3, 5 and 6 again on the grid: same values, 1 round each.

Command form:

```bash
relativist compute --codec horner --input '{"coeffs":[100,1],"x":50}' --workers 8
```
