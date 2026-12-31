---
type: fact
description: "`relativist bench` defaults to 5 repetitions and mode `local`; `--skip-g1` gives only a weak symbol-count check, and the docker-tcp stress campaign is driven by bash."
sources: [{ resource: "90037db:docs/reference/cli.md#L256-L326" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:01:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Full flags are in `docs/reference/cli.md` (SPEC-09).
- Defaults are 2 warmups and **5** repetitions, so pass `--repetitions 10` for a 10-rep campaign.
- `--mode` defaults to `local`; the other values are `sequential`, `tcp-localhost` and `tcp-network`.
- `--skip-g1` replaces the O(N!) isomorphism check with a symbol count, marked "G1 weak".
- `--campaign stress-curve` requires `--workload` (`ep_annihilation`, `dual_tree`, `condup_expansion`); its `--reps` defaults to 1; `--env docker-tcp` is driven by the bash orchestrator.
- `--csv-sparse` (SPEC-09 §3.4.5) pairs with `--representation sparse`.
- `relativist validate --detail … --summary … --rounds …` checks campaign CSVs and exits 1 on any failed hard check.
