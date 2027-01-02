---
id: contract/worker-authentication
type: contract
title: Registration and the token
aliases: [SPEC-10/R9, SPEC-10/R10, SPEC-10/R11, SPEC-10/R12, SPEC-10/R13, SPEC-10/R14, SPEC-10/R15, SPEC-10/R16, SPEC-10/R17, SPEC-10/R18, SPEC-10/R19, SPEC-10/R34, SPEC-10/R35, SPEC-10/R36, SPEC-10/T1, SPEC-10/T2, SPEC-10/T3, SPEC-10/T7, SPEC-10/T10]
modules: [relativist-core/src/security/token.rs, relativist-core/src/security/mod.rs, relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/worker.rs]
verified_by:
  - relativist-core/src/security/token.rs::test_base64_roundtrip
  - relativist-core/src/security/token.rs::test_debug_redacted
  - relativist-core/src/security/mod.rs::test_write_token_file_replaces_a_link_and_is_private
  - relativist-core/src/security/mod.rs::test_write_token_file_refuses_a_special_file
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_token_auth_success
  - relativist-core/src/protocol/coordinator.rs::test_accept_workers_token_auth_rejected
  - relativist-core/src/protocol/worker.rs::test_run_worker_auth_rejected
  - relativist-core/src/config.rs::worker_token_comes_from_the_environment_without_showing_it
  - relativist-core/src/security/token.rs::test_generate_is_random
depends_on: [concept/security-tiers]
status: current
---

- `coordinator --token auto` generates 32 random bytes from the OS generator; `--token <base64>` uses yours (44 characters). It lasts
  until the coordinator exits: no rotation or expiry, because there is one coordinator, one job and one operator.
- The coordinator shows how to connect and writes the token to `--token-file` (default `./relativist-token`), created with mode 0600
  on Unix (platform default elsewhere) under a temporary name and renamed into place, so a link at the path is not followed and, on
  Unix, no other user can read it. Elsewhere, check the permissions of the folder.
- The worker takes `--token`, else `RELATIVIST_TOKEN`, and presents it in its registration message.
- The first message is `Register { protocol_version, auth_token }`, the token as raw bytes. Reply: `RegisterAck { worker_id }` or
  `RegisterNack { reason }`. The version comes first to reject strangers and old builds early.
- A bad or missing token gets only `"authentication failed"` (no hint why), the connection is dropped and the coordinator keeps
  waiting for other workers. With no token configured, a token sent by a worker is ignored.
- Comparison is constant-time (`subtle`); the token type has no `==`, and its `Debug` prints `[REDACTED]`. That covers
  the token type only: the registration messages carry raw bytes, which their own `Debug` prints. Do not log those messages.
- By design the token is for the operator's eyes at startup only: never write it to metrics, errors, health answers or later logs.

```text
relativist coordinator -w 2 -i net.bin --bind 0.0.0.0:9000 --token auto
relativist worker --coordinator 10.0.0.5:9000 --token "<token>"
```

Payloads decode into a closed set of Rust types, so a hostile message can not run code by being deserialized.
