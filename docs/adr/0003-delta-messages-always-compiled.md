---
status: accepted
date: 2026-04-17
decision-makers: maintainer (Filipe Andrade)
---

# Delta-protocol messages are always compiled

## Context and Problem Statement

SPEC-19 section 6.2 says the delta protocol SHOULD sit behind a `delta-protocol` cargo feature, so that the
`Message` enum keeps only the v1 variants when it is off. The variants had to be added to `protocol/types.rs`.

## Considered Options

1. Always compile the variants; `GridConfig.delta_mode` decides at run time whether they are sent.
2. Gate the variants behind a `delta-protocol` cargo feature, as section 6.2 suggests.

## Decision Outcome

Option 1. Cargo features here gate optional external dependencies (`zero-copy` pulls `rkyv`), not internal
variants, and the delta variants add none. This departs from the SHOULD in section 6.2.

### Consequences

- One wire schema and one build to test; discriminants do not depend on features.
- A build that never uses delta mode still carries the variants.
- There is no `delta-protocol` feature in `relativist-core/Cargo.toml`.

Source: `docs/_archive/spec-reviews/archive/SPEC-19-section-3.4-design-choices-2026-04-17.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
