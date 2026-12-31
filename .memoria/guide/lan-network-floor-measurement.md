---
type: guide
description: "No t_network may be below RTT × round trips (else a measurement bug); wired LAN expects avg RTT 0.1–0.5 ms and ≥ 900 Mbps on a 1 Gbps link."
serve_quando: ["my distributed timings look too good and I need a physical lower bound to check them"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L118-L227" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:01Z" }
---
- proven-by: [check](../fonte/conferencia.md)

```bash
for W in 10.0.0.11 10.0.0.12 10.0.0.13 10.0.0.14; do
    echo "=== $W ==="
    ping -c 20 -i 0.2 -q "$W" | tail -2
done
```
Typical: `avg 0.1-0.5 ms`, `max 0.5-2 ms`, `mdev < 0.2 ms`. Investigate if `avg > 2 ms` or `mdev > 1 ms`.

Bandwidth:
```bash
iperf3 -s &                  # on each worker
iperf3 -c 10.0.0.11 -t 10    # from the coordinator
```
Expect `>= 900 Mbps` on a nominal 1 Gbps link.
