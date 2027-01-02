---
id: decision/wan-deployment-not-built
type: decision
title: "Running over the internet: designed, not built"
aliases: [SPEC-13/R30, SPEC-24/R1, SPEC-24/R2, SPEC-24/R3, SPEC-24/R4, SPEC-24/R5, SPEC-24/R6, SPEC-24/R7, SPEC-24/R8, SPEC-24/R9, SPEC-24/R10, SPEC-24/R11, SPEC-24/R12, SPEC-24/R13, SPEC-24/R14, SPEC-24/R15, SPEC-24/R16, SPEC-24/R17, SPEC-24/R18, SPEC-24/R19, SPEC-24/R20, SPEC-24/R21, SPEC-24/R22, SPEC-24/R23, SPEC-24/R24, SPEC-24/R25, SPEC-24/R26, SPEC-24/R27, SPEC-24/R28, SPEC-24/R29, SPEC-24/R30, SPEC-24/R31, SPEC-24/R32, SPEC-24/R33, SPEC-24/R35, SPEC-24/R36, SPEC-24/R37, SPEC-24/R38, SPEC-24/R39, SPEC-24/R40, SPEC-24/R41]
modules: [relativist-core/src/security/, relativist-core/src/protocol/]
verified_by: []
depends_on: [decision/bsp-star-topology]
status: current
---

**State.** None of the wide-area design exists. Today the token travels in clear, TLS flags are **refused** because no transport
performs the handshake (#56), timeouts are fixed, and a lost connection aborts the run. Across an untrusted network use a private
network, a VPN or an SSH tunnel.

**Context.** Volunteer-style grid computing needs workers behind home and office NATs to join over the public internet.

**Outcome (design only).** An opt-in WAN mode; on a LAN the token stays, over the internet it is never enough alone.

- Mandatory TLS 1.3 (handshake limit 10 s), as a layer inside the TCP transport, not a second transport.
- Mutual certificates, the coordinator acting as the authority: enrolled by hand, valid 24 h, revocable. Institutional sign-on was
  left out as a deployment concern.
- A relay that is a transparent forwarder (it must not inspect, modify or cache payloads) and does not depend on the reduction modules; bandwidth
  cap 100 MB/s per connection. Chosen over UDP hole punching because it is simpler and works with every NAT; punching waits until relay latency
  proves to be the bottleneck. Costs: one more hop, and a single point of failure.
- Reconnection by session id: the coordinator keeps the partition for 60 s instead of re-dispatching it at once, so a dropped link
  does not lose work. A worker returning after that is refused, so two workers never own one partition.
- Deadlines per worker from measured round-trip time (moving average, weight 0.125; 4 times it, at least 5 s), and a 300 s connect
  timeout instead of 120 s.
- At most 10 connections per minute per source address; rejections logged.
- A STRIDE threat model, with its residual risks, before any of it.

Out of scope even then: malicious workers returning false results (volunteer computing answers that with redundant execution and
voting) and federated coordinators. Encryption would close the connectivity gap, not the trust gap.
