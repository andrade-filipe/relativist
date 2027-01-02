---
status: accepted
date: 2026-04-05
decision-makers: spec review agent named in the source; merged by the maintainer (Filipe Andrade)
---

# The connect, distribute and collect timeouts have no CLI flags

## Context and Problem Statement

SPEC-06 R24 and R30 give the coordinator timeouts of 120 s (connect), 60 s (distribute) and 600 s (collect); R24
calls the first one configurable. A review noted that the defaults cannot be exercised from the command line.

## Considered Options

1. Keep them as defaults of `NodeConfig`, set only from code.
2. Add a CLI flag for each.

## Decision Outcome

Option 1. The number of flags was already growing with security and observability, tuning was not needed for the
evaluation (trusted network, stable environment), and tests can set `NodeConfig` directly.

### Consequences

- Changing one of the three needs code (`relativist-core/src/protocol/config.rs`).
- A production deployment would be a reason to revisit this.
- The later `--initial-wait-timeout` flag (SPEC-20) is a separate timer.

Source: `docs/_archive/spec-reviews/archive/SPEC-07-round2-defender.md` (last present at commit `a909c2a`). Recorded here before the archive is removed.
