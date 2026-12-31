---
type: idea
description: "Horner's method looks strictly sequential, which makes it a sharp demo of G1, and `compute --codec horner --workers 4` runs it on the in-process grid: same value as the sequential run."
serve_quando: ["I need to convince someone that a computation which looks strictly sequential gives the same result when distributed"]
sources: [{ resource: "428c707:docs/demos/horner-g1-demonstration.md#L12-L132" }, { resource: "428c707:relativist-core/src/commands.rs#L738-L869" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T20:22:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T20:23:23Z" }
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
| same, `--workers 4`, 1 round on the in-process grid | 35 / 2 | 11 | "6" | 3 | not measured again |

The last two rows compare a sequential run with a run on 4 workers. Until #134 (2026-12-31) `--codec` ignored `--workers`, and both were the same sequential run.

More evidence than one small input:

- `relativist-core/tests/horner_distributed_g1.rs` reduces Horner nets with `reduce_all` and with the in-process `run_grid` at 2, 4 and 8 workers. It compares the decoded value or, when the readback fails, the kind of decode error. Its Docker TCP case is still an ignored placeholder.
- With the net in a file, encode without reducing, reduce, then decode (built from the code, not run here):

```bash
relativist compute --codec horner --input '{"coeffs":[1,1],"x":5}' --encode-only -o horner.bin
relativist local --workers 4 -i horner.bin -o horner_out.bin
relativist decode --codec horner -i horner_out.bin
```

`local` simulates the workers in-process; `coordinator` plus `worker` takes the same `.bin` over TCP. Encoder flags: `docs/reference/cli.md#compute`; theory: `docs/theory/interaction-combinators.md`.
