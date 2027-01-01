---
type: fact
description: "Partly out of date, open the note: Work stealing, fault tolerance, discovery, job queue, GPU, WASM, GUI and more are pending; intelligent partitioning is only partly covered by FENNEL."
sources: [{ resource: "90037db:docs/reference/next-steps.md#L59-L88" }, { resource: "90037db:docs/roadmap.md#L48-L91,L197-L236" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:49Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A curl|sh installer is not wholly pending, since `scripts/install.sh` already documents `curl -sSfL .../install.sh | sh`, although `docs/roadmap.md` (§2.38) still lists it as pending (I did not check that the download works).

- **2.5 Coordinator as worker without coordinating:** lets a node switch between reducing and orchestrating; useful for federation, off the critical TCC path.
- **2.6 Work stealing (confluence-enabled):** idle workers pull from busy queues peer-to-peer, bypassing coordinator round-robin.
- **2.7 Intra-worker parallelism:** SIMD or thread pool, orthogonal to distribution. Nothing in the code provides it today; serious implementation deferred. The roadmap says v1 exposes it via the `--strict-bsp` reduction loop, but that flag only stops the coordinator from reducing border cascades, which forces more grid rounds; it adds no SIMD or threads.
- **2.8 Node discovery:** mDNS / Tailscale-aware self-assembly on LAN/VPN.
- **2.9 Fault tolerance (confluence-enabled):** v1 surfaces a worker crash as `Fatal(...)`; v2.x aims at partition reassignment.
- **2.10 Multi-tenancy / job queue:** SPEC-16 worker daemon (v0.11.0) is the operational hook; the job queue API is not designed.
- **2.11 Intelligent partitioning:** SPEC-21 round-robin, hash and FENNEL shipped (D-010 R10b/R10c); METIS-style per-graph partitioning is not implemented.
- **2.12 GPU workers:** would port the reduction loop to CUDA/Vulkan.
- **2.13 Visualization:** most likely via the SPEC-26 GUI.
- **2.14 WASM:** compile `relativist-core` for browser/edge demos; made plausible by the SPEC-26 R1-R7 restructure.
- **2.37 Tailscale:** auto-discovery and zero-config WAN, companion to 2.21.
- **2.38 Install UX:** partly shipped (SPEC-15, v0.9.0): GitHub Releases (Windows .exe, Linux .tar.gz/.deb), Docker GHCR, install script, self-update, shell completions. curl|sh installers and Homebrew tap pending.
- **2.39 GUI (Tauri v2, SPEC-26 Draft):** non-CLI users; R1-R7 shipped so `relativist-core` embeds as a library, the UI is draft.

GPU workers, WASM and the GUI are explicitly out of the TCC scope (long-range research / UX).
