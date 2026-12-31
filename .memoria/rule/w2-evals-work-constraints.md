---
type: rule
description: "W2 evals work uses no model, agent or paid action, never pushes to develop/main, runs cargo one at a time on 4 cores, and stays deterministic; its \"never merge\" into develop was the rule until 2026-12."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-19-w2-evals-foundation.md#L34-L66" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:16:34Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:27:28Z" }
---
- proven-by: [check](../fonte/conferencia.md)

W2 (evals foundation, no-cost part) constraints, from the plan of 2026-12-19.

- No model, no agent, no paid action. Validate with scripts running a reference, an empty and a broken solution.
- Relativist: branch `feature/w2-<slug>` from `origin/develop`, PR to `develop`, **never merge, never push to `develop`/`main`**.
- That only the maintainer merges into `develop` was the rule until 2026-12; now GitHub merges once the required checks and an automatic review pass, while `main` and what cannot be undone still wait for the owner.
- evals: branch `feature/w2-<slug>` from `main`, PR to `main`, never merge.
- Local cargo builds, tests, benches and mutants run one at a time on 4 cores (`taskset -c 0-3 <cmd>`).
- Determinism: no clocks, no network at verify time, sorted traversal, fixed seeds; same input, same bytes.
- Tools report status (`ok` / `empty` / `stale` / `error`), never an empty result as `ok`.
- Commit by pathspec (`git commit -m … -- <paths>`), Conventional Commits, ending with the session's `Co-Authored-By` and `Claude-Session` lines (both repos).
