---
type: fact
description: "Church numerals are the most demanding test of the IC stack: all 6 rules, mandatory sharing via DUP for mul, and a closed form that validates encode, reduce, decode."
sources: [{ resource: "90037db:docs/guides/church-arithmetic.md#L113-L175" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- They use all 6 rules: `mul` combines gamma-gamma, gamma-delta and delta-delta.
- They require sharing: `delta` (DUP) is mandatory for `mul`.
- They validate the decoder: if the decoded result matches the closed form, the whole `encode -> reduce -> decode` stack is correct.
