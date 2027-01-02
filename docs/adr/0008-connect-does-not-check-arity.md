---
status: accepted
date: 2026-04-05
decision-makers: spec review agent named in the source; merged by the maintainer (Filipe Andrade)
---

# `Net::connect` does not validate port indices against agent arity

## Context and Problem Statement

A review noted that `Net::connect` accepts a port index that the agent's symbol does not have.

## Considered Options

1. Require an arity check inside `connect`.
2. Leave it to the caller.

## Decision Outcome

Option 2. `connect` runs in every reduction rule, and the check would cost two agent lookups and two arity tests
per call. The reduction engine builds port references from agents it knows, so a bad index can only be a
programming error, not runtime data.

### Consequences

- `connect` only rejects a same-port self-connection, in debug builds.
- Code that builds references from outside input must validate them before calling `connect`.

Source: `docs/_archive/spec-reviews/archive/SPEC-02-round2-defender.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
