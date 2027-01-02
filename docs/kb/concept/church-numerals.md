---
id: concept/church-numerals
type: concept
title: Church numerals as interaction nets
aliases: [SPEC-14/R1, SPEC-14/R3, SPEC-14/R4b, SPEC-14/R2, SPEC-14/R4, SPEC-14/R5, SPEC-14/R6, SPEC-14/R7, SPEC-14/R9, SPEC-14/R10, SPEC-14/R8, SPEC-14/R11, SPEC-14/R12, SPEC-14/R13, SPEC-14/R14]
modules: [relativist-core/src/encoding/church.rs]
verified_by:
  - relativist-core/src/encoding/church.rs::test_encode_nat_0_structure
  - relativist-core/src/encoding/church.rs::test_encode_nat_1_structure
  - relativist-core/src/encoding/church.rs::test_encode_nat_2_structure
  - relativist-core/src/encoding/church.rs::test_encode_nat_normal_form
  - relativist-core/src/encoding/church.rs::test_encode_decode_roundtrip
  - relativist-core/src/encoding/church.rs::test_encode_nat_agent_count_formula
  - relativist-core/src/encoding/church.rs::test_decode_nat_rejects_non_church
  - relativist-core/src/encoding/church.rs::test_church_0_port_connections
depends_on: [concept/interaction-combinators, contract/net-types]
status: current
---

The encoding layer exists so that distributed reduction computes something a person can check (500 + 500), not only abstract graphs.
Church numerals (`n = lambda f. lambda x. f^n(x)`) were chosen because they need only CON, DUP and ERA (Lafont 1997, section 4) and
arithmetic is plain composition. Rejected: Scott numerals (cheap predecessor, but case discrimination maps badly onto three
symbols), Parigot and others (more symbols or harder reduction). The price: **unary**, n costs O(n) agents, and predecessor or
subtraction are impractical.

Shape: a CON for `lambda f`, a CON for `lambda x`, one CON per application, and n-1 DUPs in a chain sharing `f`.

- n = 0: 3 agents; `f` goes to an ERA and `lambda x` has its two auxiliary ports wired to each other (the identity). That
  self-loop is legal: never assert against it.
- n = 1: 3 agents, no DUP, no ERA. n >= 2: 2n+1 agents (n+2 CON, n-1 DUP).
- Every numeral is already in normal form. `root` is the principal port of `lambda f`, whose own slot stays disconnected.
- An application node uses p0 = function, **p1 = result, p2 = argument**.

Limits: `encode_nat` and `encode_church_into` panic above **1,000,000**; user-facing codecs reject operands above
`MAX_CHURCH_NAT` = **10,000**. `decode_nat` is read-only and returns `None`, never panics, on a non-empty redex queue or any other
shape. Encoding is pure (no I/O, no async) and `encode_church_into` builds inside an existing net, so several numerals compose
without id clashes or remapping.
