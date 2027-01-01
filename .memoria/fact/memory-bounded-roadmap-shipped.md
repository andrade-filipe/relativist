---
type: fact
description: "Roadmap 2.32 (sparse net) and 2.33 (arena recycling) are done; 2.30 (chunked generation) is implemented, but the networked coordinator does not use it."
sources: [{ resource: "90037db:docs/roadmap.md#L164-L196" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:27Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **2.30, D-010:** combines §2.27 + §2.28, glued by `generate_and_partition_chunked_with_chunk_size_and_lifetime` in `partition/streaming.rs` (the roadmap shortens the name to one that does not exist); `max_pending_lifetime` budget enforced. Outside `partition/`, only the wrappers in `merge/helpers.rs` and tests call it. The networked coordinator does not, and the bench harness deliberately builds its streamed net another way (`build_input_net_from_suite` in `bench/suite.rs`).
- **2.32, D-009 / SPEC-22 SparseNet:** HashMap representation for partitions where dense allocation would overflow.
- **2.33, D-009 / SPEC-22 free-list:** `Net.free_list: Vec<AgentId>`, LIFO in `create_agent`/`remove_agent`; `--recycle-policy {disable-under-delta,border-clean}` on the `bench` subcommand, default `disable-under-delta` (the roadmap lists other values, which the code does not accept); `validate_free_list` post-condition; `count_live_agents` excludes recycled slots.
