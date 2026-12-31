---
type: guide
description: "Before a LAN campaign run TCP loopback, a cross-machine smoke and a G1 diff against sequential; if G1 fails, do not run the campaign."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L228-L328" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**1. Loopback with the real binary** (two terminals):

```bash
relativist coordinator --workers 1 --bind 127.0.0.1:9000 --token "$(cat /tmp/rel-token)" \
    -i ~/phase3/data/ep_con_500k.bin -o /tmp/out_loop.bin -m /tmp/metrics_loop.json --log-format json
relativist worker --coordinator 127.0.0.1:9000 --token "$(cat /tmp/rel-token)" --log-format json
```

Expect exit 0, `/tmp/out_loop.bin` present, `rounds` of size 1 in `/tmp/metrics_loop.json` (lenient).

**2. Cross-machine smoke**:

```bash
# on 10.0.0.10
relativist coordinator --workers 2 --bind 0.0.0.0:9000 --token "$(cat /tmp/rel-token)" \
    -i ~/phase3/data/ep_con_500k.bin -o /tmp/out_smoke.bin -m /tmp/metrics_smoke.json --log-format json
# on 10.0.0.11 and 10.0.0.12 (ssh)
TOKEN=$(cat /tmp/rel-token)
relativist worker --coordinator 10.0.0.10:9000 --token "$TOKEN"
```

| Symptom | Likely cause |
|---|---|
| Worker hangs at `connecting to 10.0.0.10:9000` | Firewall/route: `telnet 10.0.0.10 9000` |
| Worker connects, fails to register | Token mismatch |
| Coordinator hangs at `waiting for N workers` | Incomplete registration |
| Coordinator exits with `protocol error` | Heterogeneous binary: recheck sha256 |

**3. G1 against sequential**:

```bash
relativist reduce -i ~/phase3/data/ep_con_500k.bin -o /tmp/out_seq.bin
relativist inspect -i /tmp/out_smoke.bin > /tmp/dist.txt
relativist inspect -i /tmp/out_seq.bin   > /tmp/seq.txt
diff /tmp/dist.txt /tmp/seq.txt && echo "G1 OK" || echo "G1 FAIL"
```

On `G1 FAIL`, stop.
