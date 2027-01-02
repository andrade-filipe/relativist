---
id: decision/horner-before-lambda-codec
type: decision
title: Horner, not lambda calculus, as the second codec
aliases: []
modules: [relativist-core/src/encoding/codec_lambda.rs, relativist-core/src/encoding/registry.rs]
verified_by:
  - relativist-core/src/encoding/registry.rs::default_registry_excludes_lambda
depends_on: [contract/codec-api]
status: current
---

**Context.** The codec API needed a second codec beyond Church arithmetic to show it is extensible and that distribution preserves
results.

**Options.** (a) A lambda-calculus codec (Mackie and Pinto, Var/Lam/App): general, but readback from ports is subtle and
duplication and erasure need heavy testing. (b) Horner evaluation, composed only from existing arithmetic.

**Outcome.** (b) makes the same theoretical point with no new encoding subtlety. `LambdaCodec` is in the tree and can be
registered by hand, but is not in the default registry and is not a supported feature. Admitting it needs its own requirements and
tests. Factorial, Fibonacci and matrix codecs were left for later for the same reason.
