---
id: decision/single-binary-cli-configuration
type: decision
title: One binary, flags only, no discovery
aliases: [SPEC-07/R10, SPEC-07/R44]
modules: [relativist-core/src/config.rs, relativist-cli/src/main.rs]
verified_by: []
depends_on: []
status: current
---

**Context.** A grid of up to 8 machines, set up by hand by one operator, for reproducible experiments.

**Options and outcome.**
- **One binary with subcommands** rather than one per role: one file to copy to each machine, shared code, little size cost.
- **Flags only** rather than TOML or YAML: when decided, under ten parameters per subcommand, most with a default; a file
  would add parsing and validation for no gain. Revisit for multi-cluster or composite partitioning policies. No hot reload.
- **`local` as its own subcommand** rather than `coordinator --local`: it needs no sockets, no serialization and no async runtime.
- **Workers are given the coordinator address.** Discovery (multicast, DNS-SD, etcd) is infrastructure that does not test the
  hypothesis; on a small LAN the address is known.
- **Bincode as the native net file** (`.bin`), the same encoding as the wire, so nothing is converted on the grid path. Text is for
  people to read and write.
- No web dashboard; no fault tolerance in the base mode beyond timeouts (departure recovery is a later, opt-in design).
