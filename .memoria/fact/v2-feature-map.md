---
type: fact
description: "v2 adds opt-in or auto features over the frozen v1 baseline; all are meant to preserve G1 (final net isomorphic to sequential reduce_all), but the delta protocol's formal proof is still pending; v1 behaviour changes only when a flag is set, per the v2 guide (yet that guide also lists streaming and arena as on by default)."
sources: [{ resource: "90037db:README.md#L83-L94" }, { resource: "90037db:docs/guides/v2-features.md#L12-L37" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:08:59Z" }
---
Five orthogonal features, each targeting a distinct bottleneck of distributed reduction. The v2 guide states that all preserve **G1**: the final net is isomorphic to the one from sequential `reduce_all`. For the delta protocol this is not formally proven yet: its correctness rests on amendment D3d (incremental border-redex detection equals full `merge()+findBorderRedexes()`), whose formal proof is still pending (SPEC-19 §8), backed today by an informal argument plus extensive tests.

| Feature | Cuts | Default |
|---|---|---|
| Delta protocol (SPEC-19), `--delta-mode` | number of network messages/rounds | opt-in |
| Zero-copy wire (SPEC-18), build `--features zero-copy` + `--use-zero-copy` | deserialize CPU per message | opt-in |
| Elastic grid (SPEC-20) | idle coordinator, rigid worker set | opt-in, experimental over TCP |
| Streaming generation (SPEC-21), `--chunk-size` (10000) | coordinator peak memory | on |
| Arena management (SPEC-22), `--recycle-policy` (`disable-under-delta`) | per-partition memory growth | on (safe auto-decisions) |

- Delta and zero-copy compose (fewer × cheaper messages). Streaming and arena interact tightly through the free-list.
- Arena routing between dense and sparse `build_subnet`: `--representation` for bench, automatic threshold at runtime.
- SPEC-17: `Transport` trait with `TcpTransport`, `UnixTransport` (UDS), `ChannelTransport` (in-process); `--transport tcp|unix`; TCP knobs `--keepalive`, `--send-buffer`, `--recv-buffer`, `--no-tcp-nodelay`.
- SPEC-18 wire v2: bincode v2 varint, compact `PortRef` (2-5 bytes), LZ4 above `--compression-threshold`, optional rkyv zero-copy archive on hot-path messages.

Manual: `docs/guides/v2-features.md`; flags checked against `docs/reference/cli.md`.
