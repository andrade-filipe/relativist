---
type: guide
description: "Clock skew does not invalidate wall_clock (Instant on the coordinator), but it breaks cross-node log correlation; sync with chrony, offset < 100 ms."
serve_quando: ["JSON logs from coordinator and workers on different machines appear out of order, e.g. a message arrives before it was sent"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L624-L655" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:15Z" }
---
- proven-by: [check](../fonte/conferencia.md)

`t_lan - t_localhost` needs no synced clocks: each `wall_clock` comes from `Instant::now()` on the coordinator. Correlating JSON logs across nodes does need coherent time.

```bash
sudo apt install -y chrony          # every node
sudo systemctl enable --now chronyd
chronyc tracking | grep "System time"     # |offset| < 100 ms
```

Drift > 5 s makes coordinator/worker event correlation unreadable (sent by the worker at t=12.0, received by the coordinator at t=11.5 on its clock).
