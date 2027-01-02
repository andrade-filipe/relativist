---
id: contract/cli
type: contract
title: Command line, configuration and exit codes
aliases: [SPEC-07/R1, SPEC-07/R3, SPEC-07/R4, SPEC-07/R5, SPEC-07/R6, SPEC-07/R9, SPEC-07/R22, SPEC-07/R24, SPEC-07/R25, SPEC-07/R26, SPEC-07/R43]
modules: [relativist-core/src/config.rs, relativist-core/src/commands.rs, relativist-core/src/error.rs, relativist-cli/src/main.rs]
verified_by:
  - relativist-core/src/config.rs::test_parse_coordinator_minimal
  - relativist-core/src/config.rs::test_resolve_bind_localhost_default
  - relativist-core/src/config.rs::test_resolve_bind_tailscale_default_port
  - relativist-core/src/config.rs::test_parse_strategy_unknown
  - relativist-core/src/error.rs::test_exit_code_config
  - relativist-core/src/error.rs::test_exit_code_io
  - relativist-core/src/error.rs::test_exit_code_net
  - relativist-core/src/error.rs::test_exit_code_coordinator_protocol
depends_on: [decision/single-binary-cli-configuration]
status: current
---

One binary, `relativist`. The first design had seven subcommands (`coordinator`, `worker`, `local`, `generate`, `reduce`, `inspect`,
`compute`); more were added later (`bench`, `validate`, `update`, `completions`, `encoders`, `decode`). `relativist --help` is the list.
Configuration comes from flags only, no file. The environment only supplies `RELATIVIST_TOKEN` (worker) and `RUST_LOG`.

Promises scripts rely on:
- Net files are chosen by extension: bincode `.bin` or text `.ic`, for input and output alike. `.json` is recognised and refused with
  an error (not implemented). The exceptions: `decode`, and `compute` with a codec, read or write bincode whatever the extension.
  The design limited `coordinator` and `local` to `.bin`; the code does not. A `--output` file is valid `--input`, so runs chain;
  name codec output `.bin`, because under `.ic` the next run reads the bincode as text and fails. Without `--output` the reduced net is not written; the summary on
  stdout is the output.
- `--workers` (required, at least 1), `--input`, `--max-rounds` (default unlimited), `--strict-bsp`, `--metrics`, `--strategy`
  (only `round-robin`, which is contiguous chunks; any other name is an error).
- `--bind` defaults to `127.0.0.1:9000` and also takes `HOST:PORT` and `tailscale[:PORT]`. Localhost by default so that nothing is
  exposed by accident ([[concept/security-tiers]]). The worker takes `--coordinator HOST:PORT`.

```text
relativist local --workers 4 --input net.bin --output out.bin --metrics m.csv
```

Exit codes: `0` success, including a stop at `--max-rounds`; `1` configuration; `2` file I/O or protocol (the design put I/O under 1;
the code wins; a CSV that `bench` can not write is still a `1`); `3` anything else. Usage errors caught by the argument parser exit with the parser's own code, `2`.
