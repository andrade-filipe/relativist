---
id: contract/horner-codec
type: contract
title: The horner codec and its readable envelope
aliases: [SPEC-27/R10', SPEC-27/R11', SPEC-27/R12', SPEC-27/R13', SPEC-27/R13a', SPEC-27/R14', SPEC-27/R15', SPEC-27/R16', SPEC-27/R16a', SPEC-27/R16b']
modules: [relativist-core/src/encoding/horner.rs, relativist-core/src/encoding/biguint_readback.rs, relativist-core/src/encoding/horner_oracle.rs]
verified_by:
  - relativist-core/src/encoding/horner.rs::horner_encode_canonical_case_matches_oracle
  - relativist-core/src/encoding/horner.rs::horner_decode_canonical_case_matches_oracle
  - relativist-core/src/encoding/horner.rs::horner_encode_constant_polynomial_skips_loop
  - relativist-core/src/encoding/horner.rs::horner_encode_coefficient_overflow_returns_error
  - relativist-core/src/encoding/horner.rs::horner_encode_x_overflow_returns_error
  - relativist-core/src/encoding/horner.rs::horner_encode_empty_coeffs_returns_error
  - relativist-core/src/encoding/horner.rs::horner_decode_rejects_non_nf
  - relativist-core/tests/horner_distributed_g1.rs::horner_distributed_g1_in_process_readable_subset
  - relativist-core/tests/horner_distributed_g1.rs::horner_distributed_g1_in_process_structural_isomorphism
  - relativist-core/tests/biguint_readback_independence.rs::decode_biguint_does_not_call_decode_nat
depends_on: [contract/codec-api, contract/arithmetic-nets, invariant/fundamental-property-g1]
status: current
---

Polynomial evaluation by Horner's recurrence, `acc = acc * x + a_k`. It exists to show G1 on an algorithm that is **sequential by
nature**: confluence keeps the value under any reduction order, border-redex completeness and unique ids carry that to the grid.
It composes SPEC-14 numerals with the crate-private helpers `wire_add_into` / `wire_mul_into`, which take ports so intermediate
results feed the next step in one net.

- Input `{"coeffs":[a0, a1, ...], "x": n}`, **constant term first**. Output `{"value": "<decimal>", "bit_length": n}`.
- `coeffs` non-empty; every coefficient and `x` <= 10,000, checked before any numeral is built: a bad input returns
  `EncodeError::InvalidInput`, it never panics. A constant polynomial skips the loop and has
  no redex.

**The net is always built, but only part of it can be read back.** Decoding is exact for: a constant; degree 1 with `a1 <= 1025`;
degree 2 with `a2 == 1`. Degree 3 or more, `a2 >= 2`, or `a1 >= 1026` return `UnrecognizedStructure`, by an explicit guard, rather
than a silently low number: nested multiplications leave sharing the v1 readback cannot walk. So large values are checked only
against the oracle's input side.

`horner_serial` is the pure-Rust oracle (`BigUint`, same bounds and error families). `decode_biguint` is written independently of
`decode_nat` on purpose, so that agreeing on numerals is a real cross-check.
