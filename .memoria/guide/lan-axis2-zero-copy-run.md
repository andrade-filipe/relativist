---
type: guide
description: "Axis 2 (zero-copy + delta) is planned as Axis 1 with a `--features zero-copy` build, `--use-zero-copy` on coordinator AND workers, and the same .bin inputs; as of 2026-12-26 the flag is accepted but frames still go out as bincode."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L432-L526" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:18Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. Build `cargo build --release --features zero-copy` (`relativist-core/Cargo.toml [features]`: `zero-copy = ["dep:rkyv"]`). The binary is `relativist-axis2`.
2. Add `--use-zero-copy` on coordinator and workers. Both sides need the feature compiled in. The Phase 3 doc says the handshake rejects a mismatch (SPEC-18 R20-R27); in the code the handshake checks only the protocol version and the token, so check both builds yourself.
3. Use the same Phase 3 `.bin` inputs as Axis 1 (generated in §3.6 of `docs/benchmarks/phase-3-lan.md`).

Before measuring: coordinator and worker send every message with `send_frame` (bincode v2). The rkyv sender, `send_frame_v2` (`relativist-core/src/protocol/frame.rs:304`), is called only by tests, and the TCP coordinator does not read `--delta-mode` either. Until both are wired in, these commands do not measure zero-copy or delta.

The doc writes the token flag as `--auth-token`; the CLI only has `--token` (`relativist-core/src/config.rs:203` and `:348`).

```bash
TOKEN=$(cat /tmp/rel-token)
relativist-axis2 coordinator \
    --workers 4 --bind 0.0.0.0:9000 --token "$TOKEN" \
    --delta-mode --use-zero-copy \
    --chunk-size 10000 --max-pending-lifetime 16 \
    --recv-buffer 4194304 --send-buffer 4194304 \
    --compression-threshold 1024 \
    -i ~/phase3/data/ep_con_500k.bin -o /tmp/axis2_out.bin -m /tmp/axis2_metrics.json \
    --log-format json

relativist-axis2 worker \
    --coordinator 10.0.0.10:9000 --token "$TOKEN" --use-zero-copy \
    --recv-buffer 4194304 --send-buffer 4194304 --log-format json
```

The campaign was planned with the same driver as Axis 1, `bench_phase3_locked.sh`, which was never written; the existing `reproduce_article/scripts/bench_phase3_lan.sh` does not pass `--use-zero-copy`. Planned Axis 1 → Axis 2 changes: `BIN=relativist-axis1` → `relativist-axis2`; `ZC_FLAG=` → `--use-zero-copy` (passed to coordinator and worker on every call); `RESULTS=~/phase3/results/axis1` → `.../axis2`.
