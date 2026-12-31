---
type: guide
description: "Arena defaults are recycle disable-under-delta (its delta/streaming gate is not armed by any production code yet) and dense with automatic sparse fallback; change them only to measure an alternative, reproduce an old bug, or run a net that always trips the threshold."
sources: [{ resource: "90037db:docs/guides/v2-features.md#L87-L104" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:34Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Flag | Default | Values |
|---|---|---|
| `--recycle-policy <P>` | `disable-under-delta` | `disable-under-delta`: designed as no pop while delta/streaming is active. `border-clean`: designed as pop, but validate that the id is not border-referenced; for measuring the recycle gain. Neither takes effect today, see below. |
| `--representation <R>` | `dense` | `dense` or `sparse`. Bench harness only; `coordinator`/`local` decide by the threshold. |
| `cargo build --features streaming-no-recycle` | off | Compile time: designed to always fall back to `next_id` under streaming/delta, ignoring the runtime policy (SPEC-21 R37b closure). It depends on the same gate, see below. |

**The gate is not armed in production (develop, 2026-12-26).** Both policies and the `streaming-no-recycle` feature act only when `Net.is_in_delta_round` or `Net.streaming_active` is true (`create_agent` in `relativist-core/src/net/core.rs`). Only tests set them: nothing in production sets `is_in_delta_round` to true, and `WorkerPullContext::try_transition_with_net` (`relativist-core/src/worker.rs`), which would arm `streaming_active`, has no production caller. So in real runs, delta and streaming included, `create_agent` pops from the free-list whenever it has an id, with either policy and with or without the feature.

`--recycle-policy` exists only on `bench` and accepts only the two values in the table. The guide `docs/guides/v2-features.md` says the CLI also documents `disable`, but `RecyclePolicy` has no such variant. `coordinator` does not expose the flag; its config is fixed at `DisableUnderDelta`.

Spec: `docs/specs/SPEC-22-arena-management.md`.
