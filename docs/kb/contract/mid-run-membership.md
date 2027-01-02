---
id: contract/mid-run-membership
type: contract
title: "Workers joining and leaving during a run"
aliases: [SPEC-20/M0, SPEC-20/R0c, SPEC-20/R0d, SPEC-20/R8, SPEC-20/R9, SPEC-20/R10, SPEC-20/R10a, SPEC-20/R10b, SPEC-20/R11, SPEC-20/R11a, SPEC-20/R12, SPEC-20/R12-v1, SPEC-20/R12-delta, SPEC-20/R12a, SPEC-20/R13, SPEC-20/R14, SPEC-20/R14-v1, SPEC-20/R14-delta, SPEC-20/R16, SPEC-20/R17, SPEC-20/R18, SPEC-20/R19, SPEC-20/R20, SPEC-20/R21, SPEC-20/R22a, SPEC-20/R22b, SPEC-20/R22c, SPEC-20/R28, SPEC-20/R33, SPEC-20/R33a, SPEC-20/R34, SPEC-20/R35, SPEC-20/R35-cross-spec-version-shape, SPEC-20/R35a, SPEC-20/R37a, SPEC-20/R38]
modules: [relativist-core/src/protocol/coordinator.rs, relativist-core/src/protocol/types.rs, relativist-core/src/merge/types.rs, relativist-core/src/config.rs]
verified_by:
  - relativist-core/src/protocol/coordinator.rs::qa_005_join_ack_advertises_upcoming_round_not_upcoming_plus_one
  - relativist-core/src/protocol/coordinator.rs::mf_003_worker_id_exhaustion_returns_join_nack_without_aborting
  - relativist-core/src/protocol/coordinator.rs::mf_001_join_request_protocol_version_mismatch_uses_u32_pair
  - relativist-core/tests/elastic_phase_d_option_a.rs::option_a_elastic_departure_default_is_false
depends_on: [concept/grid-cycle, concept/agent-id-allocation]
status: current
---

**What runs today:** the coordinator side of joining. **The shipped `relativist worker` never sends `JoinRequest` or `LeaveRequest`**:
one started after the run began sends `Register` and is never admitted. **Not built:** recovery of a departed worker's work
([[decision/departure-recovery-deferred]]) and joining or leaving in delta mode.

The design composes the elastic features with the four combinations of `delta_mode` and `strict_bsp`. The mode is fixed for a run,
because switching would mean migrating the saved worker state from one shape to another.

**Joining** (off by default; `--elastic-join`, also implied by `--hybrid` and `--elastic-departure`):

- Only between rounds, because every partition of a round must come from one split. A connection that arrives mid-round waits.
- The join window drains the waiting connections, then stays open `--join-window-min-ms` (50); if anyone arrived it may extend to
  `--join-window-max-ms` (500): enough to take the pending connections without noticeable cost per round, with a cap so that
  arrivals cannot drag a round out.
- A joiner sends `JoinRequest` with the same token and protocol version as a normal worker, gets `JoinAck` with the first round it
  takes part in, or `JoinNack` with the reason (a version mismatch carries both versions; the startup `RegisterNack` says it in a
  text string, although the design wanted one shape). The next split simply has one more partition.
- A `WorkerId` is never reused, so ids become sparse. Agent id ranges follow the worker's **position** in that round's split, not its
  id, or retired ids would waste id space. A joiner rejected or lost during the handshake never stops the run, even when the ids run out.

**Leaving.** By default a lost connection, or no result within the collect timeout (600 s; no CLI flag, see
`docs/adr/0007-no-cli-flags-for-round-timeouts.md`), **aborts the run**. This is the only
supported behaviour: `--elastic-departure` is experimental and unsupported. The wire has `LeaveRequest` (`AfterResult`, sent after
this round's result, or `Urgent`, for a worker that cannot finish the round) and `LeaveAck`. The worker is meant to wait for the
ack before closing, so that it does not vanish before the coordinator has recorded the leave; `Shutdown` stays reserved for an end
the coordinator decides.

**Delta-mode join (design).** The survivors return their partitions, the coordinator rebuilds the net, splits it again and sends
everyone a fresh one: that round costs as much as full-merge. Splitting the border graph in place was deferred, because joins are
rare and avoiding drift while migrating state matters more than that cost.

Some elastic metric fields (re-dispatch and reclaim counts) are always zero.

```text
relativist coordinator -w 2 -i net.bin --elastic-join
```
