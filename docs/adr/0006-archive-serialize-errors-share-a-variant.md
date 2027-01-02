---
status: accepted
date: 2026-04-16
decision-makers: spec review agent named in the source; merged by the maintainer (Filipe Andrade)
---

# `rkyv` send errors reuse `ArchiveValidationFailed`

## Context and Problem Statement

SPEC-18 lists the protocol errors of the archive path, but defines none for a failure while serializing on the
send side.

## Considered Options

1. Add an `ArchiveSerializeFailed` variant.
2. Reuse `ArchiveValidationFailed` with the reason prefixed `serialize: `.

## Decision Outcome

Option 2. The failure is rare, callers at the time treated all `ProtocolError` values alike, and a new variant
would have needed a spec change. The prefix keeps the two sides distinguishable in logs.

### Consequences

- The variant name says "validation" for a send error; read the reason string.
- A caller that must act differently on send errors would need the new variant.

Source: `docs/_archive/spec-reviews/archive/SPEC-18-section-3.5-design-choices-2026-04-16.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
