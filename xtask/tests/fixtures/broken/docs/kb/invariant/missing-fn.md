---
id: invariant/missing-fn
type: invariant
title: Verified by tests that do not exist
aliases: []
modules: []
verified_by:
  - src/lib.rs::test_present
  - src/lib.rs::test_absent
  - src/gone.rs::test_x
depends_on: [concept/orig]
status: current
---

The second and third tests do not exist.
