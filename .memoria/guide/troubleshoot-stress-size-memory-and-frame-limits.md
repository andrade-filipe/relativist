---
type: guide
description: "At stress sizes, ease coordinator OOM with more WSL2 memory (`--features zero-copy` and `--delta-mode` are not wired into the TCP run yet); bincode v1 hit the 1 GiB frame cap at 50M agents with w=1/2."
sources: [{ resource: "90037db:docs/reference/troubleshooting.md#L111-L177" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:50Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- **Coordinator OOM:** the default WSL2 VM has 15 GiB. At 50M agents, the bincode v1 serialized partition alone takes ~3–4 GB, and holding two copies (input + merge) exceeds the budget. What works today:
  - raise WSL2 memory (`.wslconfig` on Windows, e.g. `memory=24GB`).

  The manual also lists two options that do not help in the current code:
  - `--features zero-copy` (SPEC-18, designed to avoid the deserialize copy): only tests call the archived sender `send_frame_v2`, so neither the feature nor the runtime flag `--use-zero-copy` (default false) changes what is sent;
  - `--delta-mode` (SPEC-19, designed so the coordinator does not hold the merged net until the end): `local` rejects it, and `coordinator` accepts the flag but `protocol/coordinator.rs` never reads it, so the full merge still runs every round.
- **Worker swapping (Linux):** check `free -h` and `vmstat 1`. `si/so` > 0 during a run means swapping. Add RAM, or reduce `workers` or `size`.
- **Frame over the cap:** the current error is `payload too large (size …, max …)`; the manual quotes it as `protocol: frame size exceeds limit`. A serialized partition exceeded the 1 GiB cap under bincode v1 + CompactSubnet (50M, w=1/w=2). See L6 in `docs/benchmarks/limitations.md`. The manual names ROADMAP 2.23 (wire compaction) and SPEC-18 as future mitigation; from them, bincode v2 and LZ4 frame compression (from 1024 bytes by default) are now in the code. The cap is still 1 GiB, and it also applies to the declared uncompressed size of an LZ4 frame.
- **`peak_memory_bytes` missing** on Windows/macOS is expected: it is Linux-only (`/proc/self/status`).
