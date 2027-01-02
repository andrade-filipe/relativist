---
status: accepted
date: 2026-04-16
decision-makers: spec review agent named in the source; merged by the maintainer (Filipe Andrade)
---

# An archived frame is told apart by validating it against both payload types

## Context and Problem Statement

With `zero-copy`, `AssignPartition` and `PartitionResult` may travel as `rkyv` archives. The frame header has an
archive flag but no message tag, and SPEC-18 does not say how the receiver tells the two apart.

## Considered Options

1. Validate as the `AssignPartition` archive, then as the `PartitionResult` archive.
2. Add a sub-tag to the frame, which changes the header defined in SPEC-18 section 4.2.
3. Use one of the reserved flag bits as the tag.

## Decision Outcome

Option 1, in that fixed order. The source reasons that the two payload structs have different archive layouts
and that `rkyv::access` validates structure, so neither a header change nor a reserved bit (kept for forward
compatibility) is worth it for an optional optimisation.

### Consequences

- The wire header stays as specified.
- A third archived message type needs this revisited: the trial order grows and layouts must stay distinguishable.

Source: `docs/_archive/spec-reviews/archive/SPEC-18-section-3.5-design-choices-2026-04-16.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
