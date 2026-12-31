---
type: fact
description: "W3 rests on ten unconfirmed assumptions (WSL2 kernel, task images, deny rules headless, budget, leaks), each with a way to confirm and the tasks it blocks."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L452-L483" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:39Z" }
---
- proven-by: [check](../fonte/conferencia.md)

| # | Assumption | How to confirm | Blocks task |
|---|---|---|---|
| 1 | A newer WSL2 kernel has `CONFIG_NFT_FIB_INET` | the command in Task 5, after the update | 6 |
| 2 | Images of a copied task build with the variant inside | one copied task under Docker, no model | 6 |
| 3 | The control agent reads `CLAUDE.md` or `AGENTS.md` | its docs, then the pilot's logs | 22 |
| 4 | `Read` deny rules work in non-interactive campaign runs | a run whose log shows a denied read | 19 |
| 5 | A newer harness makes sense on old task trees | list the paths it names that each tree lacks | 7, 22 (each package) |
| 6 | 300 runs fit budget, disk and machine time | the pilot's table | 7, 22 |
| 7 | A maintained plugin handles `[[id]]` links | npm search | 11 |
| 8 | Pages can deploy from `develop` while `main` is default | environment settings, first deploy | 12 |
| 9 | Agent cost per spec is affordable (pilot recorded reading tokens, not writing cost) | the SPEC-04 PR | 16 |
| 10 | No doc laid over an old task tree reveals that task's fix | leak check in Task 1, again per package | 7, 22 |
