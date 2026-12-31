---
type: guide
description: "For the Phase 3 LAN campaign, generate inputs once, rsync them to every worker and verify sha256; input drift is the #1 cause of silent bugs. Use `-n` for dual-tree depth; `generate` cannot produce the planned cascade-cross files."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L228-L328" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:13:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Same matrix as Phase 2 plus the strict subset. Run in `~/phase3/data`:

```bash
for n in 500000:500k 1000000:1M 5000000:5M; do relativist generate ep-annihilation-con -n ${n%:*} -o ep_con_${n#*:}.bin; done
for d in 18 20 22; do relativist generate dual-tree -n $d -o dual_tree_$d.bin; done
relativist generate con-dup-expansion -n 1000 -o condup_1k.bin
relativist generate con-dup-expansion -n 5000 -o condup_5k.bin
# strict-BSP subset
for d in 6 10 14; do relativist generate dual-tree -n $d -o dual_tree_$d.bin; done
```

Two differences from the commands in `docs/benchmarks/phase-3-lan.md`:
- The doc writes `dual-tree -d <depth>`. `generate` has no `-d`; the depth goes in `-n`/`--size`.
- The doc's strict subset also has `cascade-cross` with n = 10, 50, 100, 500 and 1000 (`cc_10.bin`, `cc_50.bin`, `cc_100.bin`, `cc_500.bin`, `cc_1k.bin`). `generate` has no such example (`ExampleNet` in `relativist-core/src/io/generators.rs`), so those commands fail. `cascade_cross` exists only as a benchmark of `relativist bench`; the files need a new generator first.

Copy to workers and confirm byte-identical files (coordinator 10.0.0.10, workers .11–.14):

```bash
for W in 10.0.0.11 10.0.0.12 10.0.0.13 10.0.0.14; do
    rsync -av --progress ~/phase3/data/ "$USER@$W:~/phase3/data/"
done
cd ~/phase3/data && sha256sum *.bin > /tmp/input_sha256.txt
for W in 10.0.0.11 10.0.0.12 10.0.0.13 10.0.0.14; do
    diff <(ssh "$USER@$W" "cat /tmp/input_sha256.txt") /tmp/input_sha256.txt \
        && echo "$W OK" || echo "$W DRIFT"
done
```

The check as written reads `/tmp/input_sha256.txt` on each worker, but the source shows no step that creates it there. Catch drift in pre-flight.
