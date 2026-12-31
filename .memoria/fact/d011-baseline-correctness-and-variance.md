---
type: fact
description: "In the D-011 final baseline all 32 v2-post distributed slots were correct over 10 reps with CV below 0.09; v2-pre had 4 broken slots."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L208-L223" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:51Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Post-mortem rev 2026-05-05.

- Every distributed slot: `all_correct=true`, `repetitions=10`. v2-pre had 4 broken slots (partial reps at 5M w=1/2/4, and dual_22 w=2 false). v1 had 0 failures.
- Cause: Bug 1 (`freeport_redirects` propagation) and Bug 2 (`next_id = id_range.start`), fixed at `helpers.rs:382/384`, resolve the I1 violation that produced wrong reductions and the partition OOM that timed out the 5M cases. Verified by `tests/d011_partition_perf_witness.rs` and the QA-D011 BUG2 trace.
- Called the strongest positive signal in the dataset: v2-post is strictly more correct than v2-pre, back to v1's clean sweep.
- CV: v2-post 0.002–0.087, mostly below 0.03; v2-pre up to 0.196 (ep_anni 500k tcp_w1); v1 0.005–0.043. So 10 reps suffice; headline tables report median + std, no CV.
