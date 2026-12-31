---
type: guide
description: "Before a campaign, build release, pass `cargo test`, and get `correct=true` on an `ep_annihilation` (EP-ERA) size-100 smoke with 1 and 2 workers, run with `relativist bench`."
serve_quando: ["I am about to start a long benchmark run and want to avoid discovering a broken build or wrong results hours later."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L401-L466" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:11:13Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. `cargo build --release`
2. `cargo test`
3. G1 smoke; every row must show `correct=true`:
   ```bash
   cargo run --release --bin relativist -- bench --benchmark ep_annihilation --sizes 100 --workers 1,2 --mode local --repetitions 1 --warmup 0 --csv-detail smoke_detail.csv
   ```
   The `correct` column is in the file given to `--csv-detail`; the terminal shows only the total, `All correct: true`.

   The data collection plan (2026-04-09) wrote this as `--bin bench -- --benchmark EP-ERA ... --mode Local`. That form fails: `bench` is a subcommand of `relativist`, and the names accepted are `ep_annihilation` and `local`.
4. Record the environment (hardware, software versions, date/time).
5. Apply the isolation protocol.
