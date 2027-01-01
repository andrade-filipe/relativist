---
type: fact
description: "Partly out of date, open the note: Relativist is a thesis research artifact, not hardened for the open internet; run grids only on LAN, VPN or localhost."
sources: [{ resource: "90037db:SECURITY.md#L1-L63" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:10Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:10Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** `SECURITY.md` now writes the path correctly as `docs/roadmap.md` (SECURITY.md).

Research artifact from an academic thesis (TCC), **not hardened for hostile or open-internet deployment**: plain TCP by default, no per-session strong auth, no reconnect tolerance. WAN hardening is future work (`docs/roadmap.md` §2.21, SPEC-24; `SECURITY.md` writes the path as `docs/ROADMAP.md`, which does not exist on a case-sensitive filesystem). Run coordinator/worker grids on a trusted network (LAN, VPN, `localhost`).

Correctness and memory-safety bugs in the reducer, protocol or CLI are real and wanted.

**Out of scope as vulnerabilities:**
- DoS from intentionally pathological or non-terminating nets: the model is defined for terminating nets (premise P6), so resource exhaustion on adversarial input is a known boundary.
- Anything needing a deployment posture the project does not claim to support (e.g. a worker exposed to the public internet).
