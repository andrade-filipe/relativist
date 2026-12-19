---
id: invariant/beta
type: invariant
title: Beta invariant
aliases: [SPEC-02/R1]
modules: [src/lib.rs]
verified_by:
  - src/lib.rs::test_beta_holds
  - src/lib.rs::test_beta_again
depends_on:
  - concept/alpha
status: current
---

Beta holds because of [[concept/alpha]].
