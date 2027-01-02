---
status: accepted
date: 2026-04-17
decision-makers: maintainer (Filipe Andrade)
---

# `BorderGraph` derives `is_redex` itself

## Context and Problem Statement

New borders created by a CON-DUP commutation are added in a batch. Each border state carries `is_redex`, which
is derived from its two endpoints. SPEC-19 R15 asks for the insertion but fixes no signature.

## Considered Options

1. The caller passes complete `BorderState` values, `is_redex` included.
2. The caller passes `AddBorderEntry` (endpoints and workers); `add_border_states` computes `is_redex`.

## Decision Outcome

Option 2. The bit is a function of the endpoints, so the graph that owns the invariant computes it. With
option 1 a caller could insert a state whose bit disagrees with its endpoints, and a redex would be missed or
invented.

### Consequences

- `active_redexes` cannot disagree with the endpoints at insertion.
- Callers need the `AddBorderEntry` type.

Source: `docs/_archive/spec-reviews/archive/SPEC-19-section-3.2-design-choices-2026-04-17.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
