---
type: guide
description: "Freeze each LAN axis in its own locked directory with a MANIFEST.md of provenance, cluster, knobs and sha256s, then an atomic commit and a new tag (never re-tag v0.20.0-pre.1)."
serve_quando: ["I finished a benchmark campaign and must freeze the results so someone can trust and reproduce them"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L550-L623" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:31Z" }
---
- proven-by: [check](../fonte/conferencia.md)

After the campaign and CV triage, create `reproduce_article/results/locked/v2_lan_axis1_<date>/` and `..._axis2_<date>/`, each with `summary.csv`, `detail.csv`, `rounds.csv`, `per_rep_metrics/`, `run.log`, `MANIFEST.md`. Exact reference: `reproduce_article/results/locked/v2_post_d012_baseline_2026-05-05/MANIFEST.md`.

`MANIFEST.md` contents:
- **Title/Status:** `v2_lan_axis1_<date> — Campaign Manifest`; COMPLETE, Phase 3 LAN Axis 1 (bincode + delta), date.
- **Provenance:** repository github.com/andrade-filipe/relativist; branch develop; tag (v0.20.0-pre.1 or applicable); commit SHA; binary sha256; features active: streaming (SPEC-21), delta (SPEC-19), arena (SPEC-22), transport (SPEC-17); not active: zero-copy; operator Filipe Andrade Nascimento; run start/end.
- **Cluster:** switch model; coordinator CPU, RAM, OS, NIC; workers likewise (identical binary sha256); 1 Gbps single VLAN; RTT baseline (ping min/avg/max); bandwidth baseline (iperf3).
- **Knobs:** 8 bench × size combos (same as the canonical Phase 2 baseline); workers {1,2,4,8}; 10 repetitions; mode `tcp_network`; chunk-size 10000; max-pending-lifetime 16; recycle-policy `disable-under-delta` (default); delta-mode true.
- **Checksums (sha256):** `summary.csv`, `detail.csv`, `rounds.csv`, `run.log`.
- **Relationship to the baseline:** LAN subtracts Phase 2 Docker `t_localhost` component by component to extract `t_network`; compare `network_time_secs` LAN vs localhost; `compute_time_secs` must stay invariant.

Axis 2 is identical except: add `zero-copy (SPEC-18 §3.5)` to active features, remove it from inactive, use the `relativist-axis2` sha256.

Tags: e.g. `v0.20.0-lan-axis1`, `v0.20.0-lan-axis2`.
