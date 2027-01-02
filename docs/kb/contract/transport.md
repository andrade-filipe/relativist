---
id: contract/transport
type: contract
title: Transport backends, socket settings and their flags
aliases: [SPEC-17/R2, SPEC-17/R6, SPEC-17/R7, SPEC-17/R9, SPEC-17/R10, SPEC-17/R11, SPEC-17/R12, SPEC-17/R13, SPEC-17/R14, SPEC-17/R15, SPEC-17/R16, SPEC-17/R22, SPEC-17/R23, SPEC-17/R24, SPEC-17/R25, SPEC-17/R26, SPEC-17/R27, SPEC-17/R28, SPEC-17/R29, SPEC-17/R30, SPEC-17/R31, SPEC-17/R32, SPEC-17/R33, SPEC-17/R42, SPEC-17/R43, SPEC-17/R44, SPEC-17/R8]
modules: [relativist-core/src/protocol/transport.rs, relativist-core/src/protocol/tcp.rs, relativist-core/src/protocol/unix.rs, relativist-core/src/protocol/channel.rs]
verified_by:
  - relativist-core/src/protocol/tcp.rs::test_tcp_transport_round_trip
  - relativist-core/src/protocol/tcp.rs::test_tcp_nodelay_applied
  - relativist-core/src/protocol/unix.rs::test_unix_transport_round_trip
  - relativist-core/src/protocol/unix.rs::test_listen_creates_the_private_dir
  - relativist-core/src/protocol/unix.rs::test_unix_transport_stale_socket
  - relativist-core/src/protocol/transport.rs::test_default_socket_is_in_the_home_of_the_user
  - relativist-core/src/protocol/transport.rs::test_create_transport_channel_error
  - relativist-core/src/protocol/channel.rs::test_channel_transport_round_trip
depends_on: [decision/transport-trait, contract/wire-frame]
status: current
---

`--transport tcp` (default) or `unix`, on both `coordinator` and `worker`. A third backend, in memory, serves the tests and the hybrid coordinator's
own worker; it is not selectable. No transport encrypts: TLS was designed as a wrapper inside TCP and the run refuses the `--tls-*` flags today.

**TCP**, set on every accepted and connected stream before any byte: `TCP_NODELAY` on (`--no-tcp-nodelay`), send and receive
buffers **4 MiB** (`--send-buffer`, `--recv-buffer`; the kernel may cap or double them), keepalive idle **30 s**
(`--keepalive`, 0 disables), interval 10 s, 3 probes (probe count only on Linux, macOS, FreeBSD and NetBSD).

**Unix socket**, same host only, not built on Windows (selecting it there is an error).
- Default `$HOME/.relativist/run/relativist.sock`, in a folder created with mode 0700. Never a shared temporary folder:
  another user could take a fixed name first. Without an absolute `HOME`, it fails and names `--socket-path`.
- A socket left by an unclean shutdown is removed on `listen`, with a warning.
- Never wrapped in TLS: the file system already controls access.

`--socket-path` with TCP warns and is ignored. A loopback address over TCP only **suggests** `unix`.
