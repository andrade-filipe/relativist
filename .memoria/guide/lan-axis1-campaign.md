---
type: guide
description: "LAN Axis 1 (planned as bincode + delta) runs `relativist-axis1` with `--token`, coordinator 10.0.0.10 and workers 10.0.0.11..14, comparing every run with sequential `reduce`; the harness that exists is `bench_phase3_lan.sh`."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L329-L431" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:14:18Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Uses the `relativist-axis1` binary (default features). Planned to replicate on a LAN what `v2_post_d012_baseline_2026-05-05` measured on docker localhost.

The Phase 3 doc writes the token flag as `--auth-token` in these commands; the CLI only has `--token` (`relativist-core/src/config.rs:203` and `:348`), so the commands below use `--token`.

`--delta-mode` is accepted by `coordinator`, but the TCP coordinator (`relativist-core/src/protocol/coordinator.rs`) never reads it: as of 2026-12-26 the run uses the full-partition path.

Coordinator (10.0.0.10):

```bash
TOKEN=$(cat /tmp/rel-token)
INPUT=~/phase3/data/ep_con_500k.bin
OUT=/tmp/axis1_out.bin
METRICS=/tmp/axis1_metrics.json
relativist-axis1 coordinator \
    --workers 4 --bind 0.0.0.0:9000 \
    --token "$TOKEN" \
    --delta-mode \
    --chunk-size 10000 \
    --max-pending-lifetime 16 \
    --recv-buffer 4194304 --send-buffer 4194304 \
    -i "$INPUT" -o "$OUT" -m "$METRICS" \
    --log-format json
```

It blocks until the 4 workers register, then runs the rounds, prints `=== Relativist Execution Summary ===` and exits 0. The log lines the doc expects (`waiting for 4 workers to register`, `round 0 dispatched`, `round 1 collected`, `Global Normal Form`) are not emitted by the code; it logs `Coordinator listening on ...` and `Worker N registered (id=...)`.

Each worker (10.0.0.11..14), in parallel terminals or tmux/screen:

```bash
TOKEN=$(cat /tmp/rel-token)
relativist-axis1 worker \
    --coordinator 10.0.0.10:9000 \
    --token "$TOKEN" \
    --recv-buffer 4194304 --send-buffer 4194304 \
    --log-format json
```

Campaign loop. The source says "4 configs × 4 worker counts × 10 reps = 160 runs per bench". The Phase 3 doc (2026-06-26) planned the real driver as `reproduce_article/scripts/bench_phase3_locked.sh`, which does not exist. The harness in place is `reproduce_article/scripts/bench_phase3_lan.sh`: it goes over Tailscale by default (`RELATIVIST_BIND` overrides the bind), expects worker daemons (`relativist worker ... --token "<TOKEN>" --daemon`) already started by hand, and does not pass `--delta-mode`. The skeleton below is the doc's functional contract for the planned driver. Note that it omits the single-run flags `--chunk-size`, `--max-pending-lifetime` and the buffer sizes, and loops over 3 sizes.

```bash
#!/usr/bin/env bash
set -euo pipefail
TOKEN=$(cat /tmp/rel-token)
RESULTS=~/phase3/results/axis1
mkdir -p "$RESULTS"
for BENCH in ep_annihilation_con dual_tree condup_expansion; do
  for SIZE in 500000 1000000 5000000; do
    for W in 1 2 4 8; do
      INPUT=~/phase3/data/${BENCH}_${SIZE}.bin
      [ -f "$INPUT" ] || continue
      for REP in $(seq 1 10); do
        SLOT="${BENCH}_${SIZE}_w${W}_rep${REP}"
        # W workers via SSH in parallel
        for I in $(seq 1 "$W"); do
          HOST="10.0.0.$((10 + I))"
          ssh "$USER@$HOST" "relativist-axis1 worker \
              --coordinator 10.0.0.10:9000 --token $TOKEN \
              --log-format json" >"$RESULTS/${SLOT}_w${I}.log" 2>&1 &
        done
        relativist-axis1 coordinator --workers "$W" --bind 0.0.0.0:9000 \
            --token "$TOKEN" --delta-mode \
            -i "$INPUT" \
            -o "$RESULTS/${SLOT}_out.bin" \
            -m "$RESULTS/${SLOT}_metrics.json" \
            --log-format json >"$RESULTS/${SLOT}_coord.log" 2>&1
        wait
        # early G1 validation, before aggregation
        relativist-axis1 inspect -i "$RESULTS/${SLOT}_out.bin" \
            >"$RESULTS/${SLOT}_inspect.txt"
      done
    done
  done
done
```

The skeleton's worker hosts go up to `10.0.0.$((10 + W))`, so `W=8` reaches 10.0.0.18, beyond the four listed workers.

G1 validation: generate the sequential result once per input, then compare `inspect` output for every slot.

```bash
for INPUT in ~/phase3/data/*.bin; do
    OUT_SEQ="${INPUT%.bin}_seq.bin"
    relativist-axis1 reduce -i "$INPUT" -o "$OUT_SEQ"
done

diff <(relativist-axis1 inspect -i "${SLOT}_out.bin") \
     <(relativist-axis1 inspect -i "${INPUT%.bin}_seq.bin") \
     && echo "$SLOT G1 OK" \
     || echo "$SLOT G1 FAIL"
```

Phase 3 v2 expects 0 failures across all 160+ runs, matching the canonical Phase 2 baseline `all_correct=true` 32/32.
