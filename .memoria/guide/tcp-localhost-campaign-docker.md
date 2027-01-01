---
type: guide
description: "Phase 2 was planned as a subset (ep_annihilation_con, condup_expansion, dual_tree, church) in Docker with 1–8 workers and 10 reps, verifying G1 by comparing the output net with the sequential one; `relativist validate` does not do that check."
serve_quando: ["I want to repeat or extend the Docker TCP measurements comparably with the earlier runs."]
sources: [{ resource: "90037db:docs/benchmarks/DATA-COLLECTION-PLAN.md#L591-L646" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:11:13Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:46Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. `docker compose build`
2. `relativist generate <benchmark> -n <size> -o data/input.bin`. The names here are `ep-annihilation-con`, `con-dup-expansion` and `dual-tree`. There is no church example in `generate`; for those nets use the encoder, which writes the unreduced net:
   ```bash
   relativist compute --encoder church_add --input '{"a":3,"b":4}' --encode-only -o data/input.bin
   ```
   `church_mul` works the same way.
3. `NUM_WORKERS=N docker compose up`
4. Collect the output net and metrics from the `data/` volume.
5. Verify G1 against the sequential baseline: reduce the same input with `relativist reduce -i data/input.bin -o <seq.bin>`, then compare the two nets. `bench_docker_v2.sh` compares the `Agents` and `Redexes` counts of `relativist inspect -i <net>`, which is necessary but not sufficient; the full check is a manual isomorphism check. The plan also named `relativist validate`, but that command only reads the campaign CSVs (`--detail`, `--summary`, `--rounds`), not a net.
6. 10 repetitions per (benchmark, size, workers).
7. Append to the same CSVs with `mode=tcp_localhost`.

Planned subset, chosen to show interesting Phase 1 results, workers 1, 2, 4, 8:
- Profile A: ep_annihilation_con 1K, 5K
- Profile B: condup_expansion 100, 500, 1K
- Profile C: dual_tree 8, 10, 12
- Encoding: church_add (3+4, 5+5), church_mul (3*4)
