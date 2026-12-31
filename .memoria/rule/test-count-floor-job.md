---
type: rule
description: "A test-count floor is to be a `ci.yml` job after `gate` that reads the count from the uploaded `junit` artifact and compares it with a committed number, with no build."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L242-L267" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
status: deprecated
superseded_by: "../fact/what-enters-develop.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no `ci.yml`, `gate` job or uploaded `junit` artifact to build this on: `./check.sh` is the one judge and counts no floor itself, while the floor of 690 is stated as a rule in CODING_STANDARDS.md:16-17 (check.sh, .github/workflows/pr.yml).

One job in `ci.yml` after `gate`: download the `junit` artifact that `gate` already uploads, read the count and compare it with a number committed in the repo.

```bash
grep -oE '<testsuites [^>]* tests="[0-9]+"' "$JUNIT" | grep -oE '[0-9]+"$' | tr -d '"'   # 1734 on run 51441170168
```

Check: T1 floor job in `.github/workflows/ci.yml` (still to be written).
