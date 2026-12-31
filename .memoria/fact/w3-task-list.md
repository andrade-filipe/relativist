---
type: fact
description: "W3 has 25 tasks in buckets A (merge before baseline), B (branch only) and C (after baseline), split into W3a and W3b."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L19-L69" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Format: number. what (bucket, lane, depends on; size).

1. Harness as campaign variant (A, agent; 1 private PR ~300 lines)
2. 10 more eval tasks, 15 at decision 14's default, E3b (A, agent, first 20 merged; 2–3 private PRs, 5 tasks each)
3. Two adapters ready, not run, E7 (A, approval, 1; private PR ~150)
4. Campaign files pilot/baseline/cadence, E9 (A, approval, 1+3; private PR ~120)
5. Kernel supporting network isolation (A, human; no PR)
6. Pilot, 3 tasks × 1 trial × 2 cells (A, human, 1,3,4,5 + first 20; 6 runs)
7. Baseline of current harness (A, human, 2+6; ≥30 tasks × trials × 2 cells)
8. Close M3: verdict on 7 dropped rows (A, human; 1 small PR)
9. Catalog generator, tool only, K2 (A, agent; PR ~300)
10. `kb check --strict` in CI, K2 (A, approval; PR ~10)
11. Site builds in CI, K3 (A, agent; PR ~250 + lockfile)
12. Site published, K3 (A, approval, 11; PR ~60)
13. Checks for "must" rules, H2 (A, agent, rules table; for F1 the release path confirmed and PR #52 merged or moved; 4 PRs ≤150 each)
14. ADR 0003, this standard, K6 (A, approval; PR ~120)
15. Fresh gold questions, M5 (A, agent, 8; private PR ~60 questions)
16. Migrate 26 other specs, M4 (A, agent, 8+15; 22 PRs ≤70 ledger rows each)
17. Decisions in force become records, M6 (A, approval, 8; 1 list PR then ≤5 records per PR)
18. Script rewriting `SPEC-NN` comments, M7 (A, agent, first cluster of 16; PR ~250)
19. P1 slim harness, H1/H3 (B→C, approval, 1; mostly deletions)
20. P2 `AGENTS.md`, K6/S2/S3/H2/H4 (B→C, approval, 13+19; PR ~200)
21. P3 agents read the KB, K2/M8 part 1 (B→C, approval, 9,16,17,20; PR ~400)
22. Change gate, once per package (C, human, 7 + package; 1 campaign each)
23. Rewrite code comments, M7 (C, agent, 18 + P3 merged; ~6 PRs by module group)
24. Remove old corpus, M8 part 2 (C, approval, P3 merged; 2 PRs of deletions)
25. Close the wave (C, agent; 1 PR per wave ~20 lines)
