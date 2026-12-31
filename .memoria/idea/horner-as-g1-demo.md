---
type: idea
description: "Horner's method looks strictly sequential, which makes it a sharp demo of G1, but `compute --codec horner --workers 4` ignores `--workers` and reduces sequentially; use the in-process grid test or encode → `local` → decode."
serve_quando: ["I need to convince someone that a computation which looks strictly sequential gives the same result when distributed"]
sources: [{ resource: "90037db:docs/demos/horner-g1-demonstration.md#L12-L130" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:18Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`p(x) = c0 + x*(c1 + x*(c2 + ... + x*cn))` is sequential as text: the innermost parenthesis comes first. Pure functional languages typically parallelize `map` but struggle with Horner without rewriting the algorithm. In an IC net the re-association disappears: the net carries no implicit order and every strategy converges to the same normal form (G1, SPEC-01, from Lafont's strong confluence, 1997).

`coeffs[i]` is the coefficient of `x^i`. `relativist encoders list` shows the `horner` codec (also `church_add`, `church_mul`, `church_exp`, `church_sum_of_squares`).

```bash
relativist compute --codec horner --input '{"coeffs":[42],"x":99}'
relativist compute --codec horner --input '{"coeffs":[1,1],"x":5}'
relativist compute --codec horner --input '{"coeffs":[1,1],"x":5}' --workers 4
```

| Run | Agents / redexes | Interactions | Value | bit_length | MIPS |
|---|---|---|---|---|---|
| constant 42 | 85 / 0 | 0 | "42" (x ignored; decoder reads the numeral) | 6 | 0.00 |
| 1 + x, x=5, in-process | 35 / 2 | 11 | "6" | 3 | 1.90 |
| same, `--workers 4` (ignored: also sequential) | 35 / 2 | 11 | "6" | 3 | 2.00 |

The demo doc presents the third run as distributed over 4 sub-nets and as G1. The code does not do that: the `--codec`/`--encoder` path (`run_compute_with_encoder`, `relativist-core/src/commands.rs:823`) never receives `--workers` and always calls `reduce_all`. The last two rows are the same sequential reduction run twice, so their match proves nothing about G1.

What does compare the two:

- `relativist-core/tests/horner_distributed_g1.rs` reduces Horner nets with `reduce_all` and with the in-process `run_grid` at 2, 4 and 8 workers. It compares the decoded value or, when the readback fails, the kind of decode error. Its Docker TCP case is still an ignored placeholder.
- From the CLI, encode without reducing, reduce on the grid, then decode (built from the code, not run here):

```bash
relativist compute --codec horner --input '{"coeffs":[1,1],"x":5}' --encode-only -o horner.bin
relativist local --workers 4 -i horner.bin -o horner_out.bin
relativist decode --codec horner -i horner_out.bin
```

`local` simulates the workers in-process; `coordinator` plus `worker` takes the same `.bin` over TCP. Encoder flags: `docs/reference/cli.md#compute`; theory: `docs/theory/interaction-combinators.md`.
