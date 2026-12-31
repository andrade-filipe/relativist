---
id: contract/net-serialization
type: contract
title: Net serialization and equality
aliases: [SPEC-02/R24, SPEC-02/R25, SPEC-02/R26, SPEC-02/R26a]
modules: [relativist-core/src/net/core.rs, relativist-core/src/protocol/bincode_v2.rs]
verified_by:
  - relativist-core/src/net/core.rs::test_net_serde_roundtrip
  - relativist-core/src/net/core.rs::test_net_serde_structural_equality
  - relativist-core/src/net/core.rs::test_net_serde_preserves_root
  - relativist-core/src/net/core.rs::test_net_deserialize_corrupt
  - relativist-core/src/net/core.rs::qa_d009_002_from_bytes_rejects_corrupt_free_list
  - relativist-core/src/net/core.rs::test_net_equality
depends_on: [concept/net-model, decision/serde-bincode-serialization]
status: current
---

- `Net::to_bytes` / `Net::from_bytes` (bincode v2 via serde) are self-contained: a receiver with no prior
  knowledge rebuilds the whole net. `deserialize(serialize(net)) == net` under structural equality.
- **Partition-context fields are not serialized** (`freeport_redirects`, `id_range`, border shadow, recycle
  policy, round flags, counters). A round trip returns them at defaults.
- **`from_bytes` always validates the free list** (every id maps to a `None` slot, no duplicates) and returns
  `NetError::FreeListInvalid` otherwise, so a corrupt or hostile peer cannot make the next `create_agent`
  alias a live agent. This is on in release builds too.
- `Net` derives `PartialEq`/`Eq`: that is *structural* equality and needs identical `AgentId`s. For equality up
  to id renaming use `nets_isomorphic` (bench/isomorphism); `is_behaviorally_equal` compares live set,
  root, `next_id`, redex set and free-list order while ignoring trailing disconnected slots.
- TCP framing (4-byte big-endian length prefix) and the exact byte layout belong to the protocol layer, not here.
