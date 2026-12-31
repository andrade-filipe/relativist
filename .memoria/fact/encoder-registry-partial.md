---
type: fact
description: "Church arithmetic is v1's only end-to-end encode-reduce-decode pipeline; SPEC-27 is draft, with Layer 3 only partly landed."
sources: [{ resource: "90037db:docs/roadmap.md#L302-L316" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Layers from DISC-012 v2: 1 LambdaEncoder, 2 EncoderRegistry, 3 RecipeEncoder generalisation. TASK-0340 landed the `Codec` registry trait and the non-coupling guarantee. R26-R28 (refactor SPEC-25, generalise the AssignRecipe wire, worker-side dispatch) wait until SPEC-25 is implemented (M7). REST API, FFI, WASM and HVM-label support are explicitly out of scope.
