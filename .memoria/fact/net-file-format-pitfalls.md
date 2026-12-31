---
type: fact
description: "Use .bin or .ic; .json is detected but neither loads nor saves, and .ic free ports are written free(N), not free<N>."
sources: [{ resource: "90037db:docs/reference/file-formats.md#L76-L157,L158-L202" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:15:46Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:26:45Z" }
---
- proven-by: [check](../fonte/conferencia.md)

- `.json`: a recognized `NetFormat`, but load and save both return `RelativistError::Config`. Metrics JSON/CSV from `io::write_metrics` is `GridMetrics`, not a `Net`.
- `generate -o <name>.<ext>` picks the format by suffix; `reduce`, `local`, `inspect`, `coordinator` accept `.bin` or `.ic`. `worker` takes no net file (`WorkerArgs` in `relativist-core/src/config.rs` has no input argument): it receives its partitions from the coordinator. Example: `relativist generate ep-annihilation -n 5 -o net.ic && relativist reduce -i net.ic -o net_reduced.bin`.

`.ic` text (full reference: `docs/reference/file-formats.md`):
- Lines: `agent IDENT SYMBOL`, `wire port_ref port_ref`, `root port_ref` (at most one, R54; none means `net.root = None`), whole-line `#` comments, blanks. Whitespace-split.
- `port_ref` is `IDENT.PORT` or `free(N)`, N ≥ 0. `CON`/`DUP` have arity 2, `ERA` 0.
- Ports: `principal`/`p0`, `left`/`p1`, `right`/`p2`; the serializer writes the named forms and names agents `a<id>`.
- Two-pass parse; errors carry line numbers: duplicate name, unknown symbol, malformed `agent`, unknown agent/port in `wire`, ERA aux port (R9), port wired to itself (R58), free-to-free wire (R59), two roots.

Code: `io/binary.rs` (codec `protocol/bincode_v2.rs`), `io/text_dsl.rs`, `io/types.rs` (detection), `io/mod.rs`, under `relativist-core/src/`. Specs: SPEC-12, SPEC-02, SPEC-18.
