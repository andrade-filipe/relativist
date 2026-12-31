---
type: guide
description: "On real machines: connect hang = firewall on 9000/tcp; register failure = token mismatch; ProtocolVersionMismatch = heterogeneous binaries; mid-round reset = keepalive under NAT."
serve_quando: ["workers hang on connect or register, or the coordinator stalls or drops mid-round across real machines"]
sources: [{ resource: "90037db:docs/benchmarks/phase-3-lan.md#L624-L655" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:18:31Z" }
---
| Symptom | Likely cause | Fix |
|---|---|---|
| Worker stuck at `connecting to 10.0.0.10:9000` | Firewall blocks 9000/tcp | `telnet 10.0.0.10 9000` or `nc -zv 10.0.0.10 9000`; re-apply the `ufw`/`iptables` rule |
| Worker connects, fails at `register` | Token mismatch | `cat /tmp/rel-token` on all nodes; rsync if different |
| Coordinator stuck at `waiting for N workers` | A worker died silently (SSH returned 0, process died) | Read the `*_w*.log` files on the driver |
| `protocol error: ProtocolVersionMismatch` | Different binaries | Compare sha256 on all nodes; recopy from the build host |
| Axis 2 run with a non-zero-copy binary (no dedicated message, see below) | Binary built without the feature | Rebuild with `--features zero-copy`; redistribute |
| `connection reset by peer` mid-round | Keepalive too weak under NAT | Raise `--keepalive 10`, or remove NAT between nodes |

Symptoms are quoted from the LAN runbook, not from the code:

- **Version mismatch:** at register the current code prints `protocol version mismatch: expected …, received …`. `ProtocolVersionMismatch` is the name of the refusal reason for a join request.
- **Zero-copy:** the runbook lists `feature mismatch: zero-copy expected`, but the current code never prints it. Registration checks the protocol version and the token, not the feature. The only related error is `rkyv archive validation failed: …` (`relativist-core/src/protocol/error.rs:89`).
