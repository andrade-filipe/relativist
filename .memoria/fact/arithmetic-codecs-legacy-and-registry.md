---
type: fact
description: "add/mul/exp are the legacy positional form of `compute`; the codec registry holds those encoders too, plus church_sum_of_squares (its input field is `a`, not `n`) and horner."
sources: [{ resource: "90037db:docs/guides/church-arithmetic.md#L113-L175" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:11Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Legacy positional form: `relativist compute exp 2 3` (also `add`, `mul`).
- Registry form with JSON input: `relativist compute --codec church_sum_of_squares --input '{"a":5}'`.

The guide `docs/guides/church-arithmetic.md` prints the registry example as `relativist compute --codec church_sum_of_squares --input '{"n":5}'`. The code rejects that: the input requires field `a`, which is the upper bound n, and has no `n` alias, so parsing fails with a missing field error (`relativist-core/src/encoding/codec_church.rs:109-116`).

Registered codecs, listed by `relativist encoders list` or `relativist codecs list`: `church_add` (a + b), `church_exp` (a ^ b), `church_mul` (a * b), `church_sum_of_squares` (1^2 + 2^2 + ... + n^2), `horner` (polynomial evaluation via Horner's method).
