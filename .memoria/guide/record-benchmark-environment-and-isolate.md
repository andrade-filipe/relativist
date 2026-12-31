---
type: guide
description: "Before measuring, isolate the machine (performance governor, load < 0.5, no updates or apps) and record hardware, toolchain and network figures."
serve_quando: ["My benchmark timings vary between runs, or I am about to measure on real machines and must record the setup."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L401-L466" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Record for the article's Section 4 (Experimental Setup):
- CPU model, cores/threads, base and boost clock; RAM; disk (matters only for Docker image loading); OS; kernel.
- Rust toolchain pinned in `rust-toolchain.toml`; `docker --version`; `docker compose version`; glibc.
- For TcpNetwork: network type (Gigabit Ethernet, WiFi); `ping -c 100 <peer>` min/avg/max; `iperf3 -c <peer>` throughput; number of physical machines (4 or 8); each machine's CPU and RAM if they differ.

Isolate:
1. Close unneeded applications (browsers, IDEs, chat).
2. Set the High Performance power plan; on Linux `cpupower frequency-set -g performance`.
3. Disable automatic updates during the run.
4. Check `uptime` load average is below 0.5.
5. Record `uptime` and `free -h` before and after the campaign.
