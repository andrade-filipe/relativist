---
type: guide
description: "The TCC target is 9 identical wired machines (1 coordinator + 8 workers, full SPEC-09 R27); 5 machines is acceptable with a caveat in the manifest; all run one binary with the same sha256 on one switch."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L53-L117" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
---
R27 asks for "pelo menos 4 e 8 workers".

| Option | Machines | LAN configs | Meets R27 |
|---|---|---|---|
| A | 5 (1+4) | W ∈ {1,2,4} | Partly: 4 yes, 8 no; document the exclusion |
| B | 9 (1+8) | W ∈ {1,2,4,8} | Fully |
| C | 3 (1+2) | W ∈ {1,2} | No; protocol validation only, not an official Phase 3 |

**TCC target: option B.** Option A is acceptable with a caveat in the manifest. Option C is only a smoke test.

Per machine (homogeneous):
- CPU ≥ 4 physical cores (a worker runs `reduce_all` single-threaded).
- ≥ 4 GiB free RAM (worst case `ep_annihilation_con=5M` w=1: ~1.5 GiB).
- ≥ 2 GiB free disk (`output.bin` + `metrics.json` per run).
- Linux (Debian/Ubuntu/Fedora/Arch); tooling assumes POSIX (ssh/scp/rsync).
- 1 Gbps Ethernet; Wi-Fi adds 5–10× jitter.

**Why homogeneity:** `t_network = t_lan - t_localhost` assumes the wire is the only difference from Phase 2. A different CPU or binary mixes hardware delta into network delta.
- One CPU model everywhere (identical desktops).
- Compile **once** on the build host and `scp`; never recompile per machine. This section names tag `v0.10.0-bench`, while the setup section of the same doc checks out `v0.20.0-pre.1` or the target v2 tag: settle which before building.
- Before starting, confirm the same `relativist --version` and binary sha256 on all nodes.

Topology: coordinator `10.0.0.10`, workers `10.0.0.11`–`.18`. One switch, not a router; same VLAN / L2 broadcast domain; cable; no heavy external traffic during the campaign; static IPs or reserved DHCP leases.
