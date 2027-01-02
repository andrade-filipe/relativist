---
id: contract/arithmetic-nets
type: contract
title: Arithmetic nets, root discovery and readback
aliases: [SPEC-12/R53, SPEC-14/R15, SPEC-14/R16, SPEC-14/R17, SPEC-14/R18, SPEC-14/R20, SPEC-14/R22, SPEC-14/R23, SPEC-14/R24, SPEC-14/R25]
modules: [relativist-core/src/encoding/arithmetic.rs, relativist-core/src/commands.rs]
verified_by:
  - relativist-core/src/encoding/arithmetic.rs::test_add_correctness
  - relativist-core/src/encoding/arithmetic.rs::test_mul_correctness
  - relativist-core/src/encoding/arithmetic.rs::test_exp_reduction_completes
  - relativist-core/src/encoding/arithmetic.rs::test_decode_nat_or_shared_rootless_composed
  - relativist-core/src/encoding/arithmetic.rs::test_sum_of_squares_small
  - relativist-core/tests/compute_output_writes_reduced_net.rs::compute_with_output_persists_normal_form_decodes_to_expected_value
depends_on: [concept/church-numerals, contract/reduction-loop]
status: current
---

`build_add(a, b)`, `build_mul(a, b)`, `build_exp(base, exp)` build the full lambda combinator applied to two numerals
(`add = lm ln lf lx. m f (n f x)`, `mul = lm ln lf. m (n f)`, `exp = lm ln. n m`), so the net has redexes that do the work.
Interactions grow as O(a+b), O(a*b) and O(base^exp).

**Reading a result takes an extra step.** Arithmetic nets have `root = None`; the output hangs on `FreePort(0)`. After reducing,
call `discover_root`, which **changes the net** (it disconnects that port): save or compare first.

Normal forms are not always canonical numerals:

- addition: canonical, `decode_nat` reads it;
- multiplication: the chain is shared through DUPs; `decode_nat_or_shared` (or the fallback in `compute`) reads it;
- exponentiation with exp >= 2: the net is a correct normal form but shares through **DUP cycles**, and no readback here decodes
  it. `compute` prints "(non-decodable normal form)". `exp = 0` is special-cased to `encode_nat(1)`, because `n m` yields the
  identity there.

`build_sum_of_squares(n)` chains additions over squares computed **in Rust**: composing multiplications inside the net leaves
nested sharing that readback cannot traverse. It demonstrates an expanding workload; it does not distribute the squaring.

`relativist compute add|mul|exp a b [--workers N]` encodes, reduces (`reduce_all`, or the in-process grid with `--workers`) and
prints the result, so that one command shows the whole pipeline; `--metrics` is written only for a grid run. This positional
form does not apply the 10,000 operand cap.

For distribution: additions are close to independent annihilations; multiplication expands then collapses, over several rounds;
exponentiation has deep sequential dependencies and should not be expected to speed up. Small problems do not pay for
distribution (break-even estimated at 5,000 to 10,000 redexes per worker).

Factorial is not built: recursion needs a fixed-point combinator, whose self-referential net is hard to encode and may not
terminate.
