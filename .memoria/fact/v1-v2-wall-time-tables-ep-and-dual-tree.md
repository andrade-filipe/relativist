---
type: fact
description: "Median wall time of v2-post is 1.28–2.93× v1 on ep_annihilation_con and dual_tree TCP slots, and 0.86–1.24× on sequential."
sources: [{ resource: "90037db:docs/analysis/D011-final-baseline-analysis-2026-05-04.md#L38-L85,L86-L126,L127-L140" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:58:44Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Median seconds; post = v2 after the fix.

| bench size mode | v1 | v2-pre | v2-post | post/v1 | post/pre |
|---|---|---|---|---|---|
| ep 500k seq | 0.332 | 0.798 | 0.376 | 1.13 | 0.47 |
| ep 500k tcp/1 | 0.299 | 1.092 | 0.468 | 1.57 | 0.43 |
| ep 500k tcp/2 | 0.379 | 1.300 | 0.571 | 1.51 | 0.44 |
| ep 500k tcp/4 | 0.409 | 1.333 | 0.677 | 1.65 | 0.51 |
| ep 500k tcp/8 | 0.551 | 1.714 | 1.114 | 2.02 | 0.65 |
| ep 1M seq | 0.539 | 1.279 | 0.553 | 1.03 | 0.43 |
| ep 1M tcp/1 | 0.574 | 1.453 | 0.927 | 1.62 | 0.64 |
| ep 1M tcp/2 | 0.821 | 3.137 | 1.157 | 1.41 | 0.37 |
| ep 1M tcp/4 | 0.853 | 3.022 | 1.317 | 1.54 | 0.44 |
| ep 1M tcp/8 | 1.147 | 3.593 | 2.045 | 1.78 | 0.57 |
| ep 5M seq | 2.488 | 6.923 | 2.714 | 1.09 | 0.39 |
| ep 5M tcp/1 | 3.174 | 9.983 | 5.703 | 1.80 | 0.57 |
| ep 5M tcp/2 | 5.038 | 23.013 | 7.421 | 1.47 | 0.32 |
| ep 5M tcp/4 | 5.549 | 22.715 | 8.017 | 1.44 | 0.35 |
| ep 5M tcp/8 | 7.259 | 25.894 | 11.756 | 1.62 | 0.45 |
| dual 18 seq | 0.219 | 0.564 | 0.272 | 1.24 | 0.48 |
| dual 18 tcp/1 | 0.165 | 0.350 | 0.261 | 1.58 | 0.75 |
| dual 18 tcp/2 | 0.237 | 0.677 | 0.414 | 1.75 | 0.61 |
| dual 18 tcp/4 | 0.225 | 0.776 | 0.501 | 2.23 | 0.65 |
| dual 18 tcp/8 | 0.246 | 0.982 | 0.721 | 2.93 | 0.73 |
| dual 20 seq | 0.446 | 0.945 | 0.444 | 1.00 | 0.47 |
| dual 20 tcp/1 | 0.470 | 1.268 | 0.791 | 1.68 | 0.62 |
| dual 20 tcp/2 | 1.061 | 3.186 | 1.408 | 1.33 | 0.44 |
| dual 20 tcp/4 | 1.000 | 2.952 | 1.570 | 1.57 | 0.53 |
| dual 20 tcp/8 | 1.117 | 3.091 | 1.904 | 1.70 | 0.62 |
| dual 22 seq | 1.535 | 2.993 | 1.316 | 0.86 | 0.44 |
| dual 22 tcp/1 | 1.931 | 5.865 | 3.627 | 1.88 | 0.62 |
| dual 22 tcp/2 | 5.025 | 16.748 | 6.438 | 1.28 | 0.38 |
| dual 22 tcp/4 | 5.045 | 15.946 | 7.145 | 1.42 | 0.45 |
| dual 22 tcp/8 | 5.370 | 15.828 | 8.170 | 1.52 | 0.52 |

The analysis summarizes the TCP gap as "1.4–2.0×" (RF-01 title); the slot-by-slot range is 1.28–2.93×, excluding the condup outlier.
