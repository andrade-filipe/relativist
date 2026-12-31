---
type: decision
description: "The TCC reports v1 as a clean negative result: correctness holds (0 failures in 4490 executions) but O(N) partition/merge structurally exceeds O(N) reduction."
sources: [{ resource: "90037db:docs/roadmap.md#L237-L301" }, { resource: "90037db:reproduce_article/README.md#L58-L111" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:02:35Z" }
---
- proven-by: [check](../fonte/conferencia.md)

On local/localhost hardware, distribution overhead structurally exceeds the parallel gain. It is scientifically valuable because it:
- identifies the bottleneck (c_o/c_r = 2.2, needs < 0.5);
- shows it is architectural, not scale-dependent (N cancels);
- quantifies the v2 target (77% overhead cut via 2.26 + 2.34 + 2.35).

This is why the break-even analysis and Phase 3 LAN matter. LAN is pending (harness `bench_phase3_lan.sh`); it is where the v2 delta protocol is expected to cross break-even (`docs/reference/next-steps.md`).
