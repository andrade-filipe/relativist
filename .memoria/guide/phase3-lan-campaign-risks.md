---
type: guide
description: "The critical LAN campaign risks are a mismatched or wrong-feature binary and mixed axes; also watch Wi-Fi fallback, switch saturation, coordinator OOM and firewall reset."
serve_quando: ["I am about to run a long multi-machine benchmark and want to know what can silently ruin it"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L656-L685" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:00:15Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| Risk | Prob / impact | Mitigation |
|---|---|---|
| A machine with a different binary | low / critical | sha256 in pre-flight |
| Axis 2 built with wrong features | low / critical | separate `cargo build --release --features zero-copy`; distinct sha256 |
| Axis 1 and 2 mixed | low / critical | swap the binary on all nodes before the second axis |
| Switch saturates mid-run | medium / high | announce the window; run off-hours |
| Coordinator OOM-killed | low / high | `>= 4 GiB` free; `vm.overcommit=1` |
| Wi-Fi fallback | medium / high | `nmcli radio wifi off` on every node |
| Token leak | low / medium | `chmod 600` everywhere |
| Firewall reset after reboot | medium / medium | persist `ufw`/`iptables` |
| Clock drift > 5 s | low / low | chrony + check |
| 6 h window ends mid-run | medium / low | restartable driver that skips configs with an existing `.json` |

References: SPEC-09 (R25 modes, R27 TcpNetwork MUST, R31 10 reps), SPEC-07 R41 (bare metal), SPEC-05 R30a (lenient vs strict BSP), SPEC-06 (wire, handshake, token, PROTOCOL_VERSION), SPEC-10 (3-level auth), SPEC-17 (TCP transport, keepalive, buffers), SPEC-18 (bincode v2, zero-copy), SPEC-19 (delta, BorderGraph, R37 version handshake), SPEC-21 (chunk-size, max-pending-lifetime), SPEC-22 (recycle-policy, dense/sparse). The baseline `MANIFEST.md` under `v2_post_d012_baseline_2026-05-05/` is the Phase 2 subtrahend; `docs/analysis/D011-final-baseline-analysis-2026-05-04.md` §6 gives the compute/network/merge state, where LAN network is the unmeasured part.
