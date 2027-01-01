---
type: guide
description: "Do not assume Axis 2 used rkyv: the JSON logs cannot confirm it (the runbook's fields do not exist), and in the current code the coordinator and worker send bincode even with --use-zero-copy."
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L432-L526" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:25:58Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The LAN runbook warns of a silent bincode fallback. `docs/guides/v2-features.md` (section "Zero-copy wire format (SPEC-18)") says there is no silent downgrade (the handshake fails). The code sides with the runbook:

- Registration checks the protocol version and the token, not the zero-copy feature.
- `--use-zero-copy` is stored in the transport config, but only tests call `send_frame_v2`, the function that writes rkyv frames. The coordinator and worker call `send_frame`, which writes bincode.

The runbook proposes these checks on the JSON logs. **Neither can find anything in the current code**, with or without rkyv: no log has a `handshake_complete` event, a `frame_flags` field or a `feature_zero_copy` field.

```bash
# intended: frames received with FLAG_ARCHIVED in the header
jq 'select(.fields.frame_flags // "") | contains("rkyv")' axis2_coord.log | head -5
# intended: handshake records feature_zero_copy=true on both sides
jq 'select(.fields.event == "handshake_complete") | .fields' axis2_coord.log
```

An empty result therefore proves nothing. `FLAG_ARCHIVED` itself is real: it is bit `0b0000_0010` of the flags byte, the last of the 9 header bytes (`relativist-core/src/protocol/frame.rs`). Confirming the path from the logs would first need code that logs it.

Caution (from reading the filter, not run): the first command also looks malformed, because `""` is truthy in jq and `contains` then applies to the whole object. `select((.fields.frame_flags // "") | contains("rkyv"))` is the likely intent.
