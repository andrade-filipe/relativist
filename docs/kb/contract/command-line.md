---
id: contract/command-line
type: contract
title: "The relativist command line"
aliases: [SPEC-13/R41, SPEC-13/R41a, SPEC-13/R42, SPEC-13/R43, SPEC-13/R44, SPEC-13/R45, SPEC-13/R45a, SPEC-13/R46, SPEC-13/R47, SPEC-13/R48, SPEC-13/R48a, SPEC-15/R20]
modules: [relativist-core/src/config.rs, relativist-core/src/commands.rs, relativist-core/src/io/mod.rs]
verified_by:
  - relativist-core/src/config.rs::test_parse_reduce
  - relativist-core/src/config.rs::test_parse_compute
  - relativist-core/src/config.rs::test_parse_worker_daemon
  - relativist-core/tests/cli_integration.rs::test_local_mode_roundtrip
  - relativist-core/src/io/mod.rs::test_load_json_not_supported
depends_on: [concept/grid-cycle]
status: current
---

Subcommands and flags are listed in `docs/reference/cli.md`. What the list does not say:

- `reduce` and `local` are deliberately separate. `reduce` calls `reduce_all` with no partitioning: it is the sequential baseline.
  `local` runs split, reduce and merge in one process, so it exercises the code a distributed run depends on. Their results must be
  equivalent (G1). `local` calls `run_grid` directly, not the protocol over an in-memory transport.
- `local` accepts the `--hybrid` and `--elastic-*` flags, and its grid loop does nothing with them
  ([[contract/mid-run-membership]]).
- The coordinator binds `127.0.0.1:9000` by default: nothing is encrypted, so listening wider is an explicit choice. `--bind
  tailscale[:PORT]` asks the Tailscale daemon for the machine's address.
- Nets load from `.bin` (bincode) and `.ic` (text). `.json` is recognised and refused with an error.

```text
relativist reduce -i net.bin                      # baseline
relativist local  -w 4 -i net.bin                 # grid loop, one process
relativist coordinator -w 2 -i net.bin            # waits for 2 workers
relativist worker -c 127.0.0.1:9000 [--daemon]
```
