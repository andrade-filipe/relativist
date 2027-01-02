---
id: contract/codec-api
type: contract
title: Encoder, Decoder, Codec and the registry
aliases: [SPEC-27/R1, SPEC-27/R2, SPEC-27/R3, SPEC-27/R4, SPEC-27/R5, SPEC-27/R6, SPEC-27/R7, SPEC-27/R8, SPEC-27/R17, SPEC-27/R18, SPEC-27/R19, SPEC-27/R20, SPEC-27/R21, SPEC-27/R22, SPEC-27/R23, SPEC-27/R24, SPEC-27/R25, SPEC-27/R26, SPEC-27/R27, SPEC-27/R28]
modules: [relativist-core/src/encoding/traits.rs, relativist-core/src/encoding/registry.rs, relativist-core/src/encoding/codec_church.rs, relativist-core/src/commands.rs]
verified_by:
  - relativist-core/src/encoding/registry.rs::default_registry_contains_5_v3_codecs
  - relativist-core/src/encoding/registry.rs::register_duplicate_name_rejected
  - relativist-core/src/encoding/registry.rs::encode_and_validate_rejects_net_with_no_redex
  - relativist-core/src/encoding/registry.rs::default_registry_excludes_lambda
  - relativist-core/src/encoding/codec_church.rs::church_codec_exp_a_is_base_b_is_exponent
  - relativist-core/src/encoding/codec_church.rs::church_codec_rejects_a_above_max_church_nat
  - relativist-core/src/encoding/codec_church.rs::church_wrong_op_rejected
  - relativist-core/src/encoding/codec_church.rs::church_codec_object_safe
  - relativist-core/tests/decode_subcommand.rs::decode_on_unreduced_bin_returns_clear_error_no_panic
  - relativist-core/tests/compute_encode_only.rs::encode_only_does_not_reduce_redexes_remain_in_queue
depends_on: [concept/church-numerals, contract/arithmetic-nets]
status: current
---

The boundary between a problem domain and the reducer, so a third party can add an encoding without forking. It changes no IC
invariant: a codec produces ordinary nets. Input is **opaque JSON bytes** (each codec picks its schema; chosen over a parsed value
so any serde format works inside), output a JSON value.

- `Encoder::encode`, `Decoder::decode`, and `Codec` = both plus a description (object-safe).
- **Encode contract**, enforced by the registry, not by each codec: E1, wires between agents are symmetric, point at live agents and
  never at their own port; E2, at least one redex. A codec may declare that a given input is already in normal form
  (`accepts_normal_form_input`), which skips E2 only.
- `DecodeError::NotNormalForm` (reported by the `horner` readback) counts **valid** active pairs after pruning stale
  entries, never the raw queue length: a merged net may carry stale entries and would be rejected falsely.
- A duplicate name is an error. Registration is compile-time; no plugin loading, no other languages.

`default_registry()` holds five: `church_add`, `church_mul`, `church_exp`, `church_sum_of_squares`, [[contract/horner-codec]]
(`horner`). The Church codec takes `{"op","a","b"}` (`exp`: a is the base; `sum_of_squares` ignores `b`; a given `op` must match
the codec; operands up to 10,000) and returns `{"result": n}`, without an interaction count.

CLI: `encoders list` (alias `codecs`); `compute --encoder <name> --input '<json>'` (or `--codec`; passing both is a conflict, on
purpose, instead of the last one silently winning), reducing with `reduce_all` or `--workers N` and decoding on the merged net only;
`--encode-only -o` writes the unreduced `.bin` for a coordinator and `decode --codec <name> -i` reads the reduced one back, finding
the root itself.

`RecipeEncoder` (each worker generates its own partition from a small deterministic recipe) exists as a trait with a demo
implementation only; no coordinator or wire path uses it. Codecs never need it.
