---
type: fact
description: "Streaming is default on coordinator/local (eager on bench), pays off above about 10M agents and not below 100k; FENNEL may lose 5-10% locality."
sources: [{ resource: "90037db:README.md#L83-L94" }, { resource: "90037db:docs/guides/v2-features.md#L71-L86" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:14Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- Chunked generate → partition → dispatch bounds coordinator peak memory to O(chunk_size + border_state + pending) instead of O(total_agents).
- Forward references (e.g. `dual_tree` roots before children) wait as `PendingConnection`; one unresolved beyond `--max-pending-lifetime` (16) batches aborts the run (leak guard).
- `--streaming-strategy round-robin` (default): zero state, matches eager and v1 `ContiguousIdStrategy` exactly. `fennel` (`--fennel-alpha` 1.0): caches `AgentId->WorkerId`, ~8 bytes/agent (8× smaller than the materialised net), better locality when neighbours share a batch, but may lose ~5-10% locality because the heuristic sees only data up to the current batch.
- Use for >10M agents (where ~64 B × total_agents won't fit before first dispatch) or a coordinator with less RAM than workers. Skip for small nets (<100k agents): chunk-management overhead outweighs the memory saving, and the `10000` default is already reasonable there.
- Coordinator CPU overhead stays under 5% of wall-clock at `chunk_size=10000`.
- `--chunk-size` 10000 on `coordinator`/`local` (default on since v0.20-pre); `4294967295` (`u32::MAX`) forces the eager v1-equivalent path. On `bench`, omitting it means eager. Keep eager for v1-baseline reproduction and bisects.
- `--dispatch-mode auto|push|pull` (default `auto`).
- Correctness depends on the free-list being protected under streaming (SPEC-22 R10b/c).
- `generate -o file.bin` still materialises the full net; streaming covers only disk → workers.
- The streaming `Message` variants moved `PROTOCOL_VERSION` to 5.
