---
id: contract/wire-messages
type: contract
title: The Message enum, its order and the protocol version
aliases: [SPEC-06/R1, SPEC-06/R2, SPEC-06/R3, SPEC-06/R3a, SPEC-06/R3b, SPEC-06/R4, SPEC-06/R5, SPEC-06/R12, SPEC-06/R13, SPEC-06/R14, SPEC-18/R3, SPEC-18/R4, SPEC-18/R28, SPEC-18/R29, SPEC-18/R30, SPEC-18/R31, SPEC-18/R33, SPEC-19/R31, SPEC-19/R32, SPEC-19/R34, SPEC-19/R35a, SPEC-19/R37]
modules: [relativist-core/src/protocol/types.rs, relativist-core/src/protocol/coordinator.rs, relativist-core/src/partition/compact.rs]
verified_by:
  - relativist-core/src/protocol/types.rs::test_message_discriminant_stability
  - relativist-core/src/protocol/frame.rs::v2_pipeline_round_trip_all_message_variants_compressed
  - relativist-core/src/protocol/frame.rs::v2_pipeline_round_trip_all_message_variants_uncompressed
  - relativist-core/src/protocol/coordinator.rs::coordinator_rejects_v1_worker_with_register_nack
  - relativist-core/src/protocol/worker.rs::worker_terminates_on_version_mismatch_nack
  - relativist-core/tests/wire_v4_protocol_version_bump.rs::protocol_version_strictly_one_above_predecessor
  - relativist-core/src/partition/compact.rs::round_trip_preserves_free_list_order
  - relativist-core/src/partition/compact.rs::nets_equivalent_helper_compares_free_list
depends_on: [contract/wire-frame, contract/net-serialization]
status: current
---

One `Message` enum carries both directions. Live today: `Register`, `RegisterAck`, `RegisterNack`, `AssignPartition`,
`PartitionResult`, `Shutdown`, `Error` (the coordinator handles it; no worker sends it), and it handles the elastic join
and leave messages. The delta messages ([[contract/delta-round]]) and `RequestWork`/`NoMoreWork` (streaming pull dispatch) are defined
but the TCP run never sends them. Delta variants are always compiled, not feature-gated:
`docs/adr/0003-delta-messages-always-compiled.md`.

- **Order is the format.** The discriminant is the position, so a variant is only ever appended at the end.
- **Version.** `Register` opens a session and carries `PROTOCOL_VERSION` (7); an elastic mid-run join opens with `JoinRequest`,
  which carries it too. A different version at `Register`, older or newer, gets a `RegisterNack` with "protocol version
  mismatch: expected N, got M", and a single-run worker exits with that error. There is no compatibility mode: one deployment, one
  version. That check is why no decoder needs to tolerate a missing or extra field.
- **Bump `PROTOCOL_VERSION` and `PREVIOUS_LIVE_VERSION` together** on any layout change of a message or of anything inside it.
  Write tests against the constants, never a literal: several changes queue for the next number.
- **A partition travels as `CompactSubnet`** (live slots only). It must carry every `Net` field the receiver needs, in order.
  `free_list` was once left out: in-process tests stayed green while TCP silently emptied it. The order matters because it
  decides which id `create_agent` returns next. A new `Net` field needs the same question.
