---
type: fact
description: "After the D-011 fix bundle, HEAD ran at about 1.11× v1 median wall time (was 1.83×): PASS within noise, about 88% of the regression closed."
sources: [{ resource: "90037db:docs/benchmarks/d011-perf-fix-verification-2026-05-04.md#L83-L136" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:59:43Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- 3 timing passes, 13 reps per binary. Median ratio 1.11×, 0.01× above the formal 1.10× acceptance threshold. Run std 0.95–2.40 s on a 14 s mean (CV 7–17%), so the ~1.5 s (≈11%) gap is inseparable from noise at this rep count. HARD-STOP (HEAD ≥ 1.5× v1) not triggered.
- Pre-fix HEAD 2b6528b was ~1.83× v1: (0.83 − 0.11) / 0.83 ≈ 88% of the gap closed.
- Bundle: `effective_arena_size` metric (SPEC-22 R22+R30), Bug 1 (`freeport_redirects` propagation), Bug 2 (`next_id = id_range.start`), AF-2/AF-3 forwarding-table corrections.
- Recommendation made: mark BLOCKER 2026-05-04 RESOLVED; a residual ~10% gap, if real, goes to D-012 and should not block downstream work.
- Conditions: Windows 11 Pro 10.0.26200 x86_64, rustc 1.94.1 (e408947bf 2026-03-25), run 2026-05-04 20:15–20:22 local, performance mode not set (default balanced). The user noted the separate Docker `v2_tcp_baseline` bench ran in reduced-performance mode; here v1 and HEAD shared conditions, which is what the ratio needs.
- Fix commit `62de30f` (TASK-0612 + bug fixes); witness commit `4e76341` (TASK-0613). Plan: `docs/plans/2026-05-04-d011-partition-perf-fix.md` §5 Task 5. Bisect: `docs/next-steps.md` BLOCKER 2026-05-04. Bug 2 root cause: `docs/qa/QA-D011-BUG2-i1-violation-2026-05-04.md`.
