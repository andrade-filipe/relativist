---
type: fact
description: "Default lenient BSP also drains cross-partition cascades so most benchmarks finish in one round; use `--strict-bsp` to see per-round cost and RTT."
sources: [{ resource: "90037db:docs/guides/local-grid.md#L108-L151" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

With `--strict-bsp=false` (default), `reduce_all` after the merge drains the whole queue, including cascades from border resolution, so most benchmarks converge in one round. Strict mode processes the queue once per round; new redexes wait for the next. `cascade-cross(N)` with `workers >= 2` finishes in exactly N rounds, matching theory, so it is the case for observing real per-round cost (and real RTT in TCP mode).

```bash
relativist generate cascade-cross -n 100 -o cc100.bin
relativist local -w 2 -i cc100.bin --strict-bsp -m strict_metrics.json
```

`local` does not show real network cost (use `coordinator` + `worker`, `docs/guides/distributed-tcp.md`) or pure sequential cost (use `reduce`).
