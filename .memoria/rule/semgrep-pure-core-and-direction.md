---
type: rule
description: "Core purity and the dependency direction of `reduction/` and `protocol/` are enforced by blocking semgrep rules in `.semgrep/core.yml` (`core-is-pure`, `direction-reduction`, `direction-protocol`); S3 (`net/`, `partition/`, `merge/`) is still missing and must skip `#[cfg(test)]`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L144-L241" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:02Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:28:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The core (`net`, `reduction`, `partition`, `merge`) has no async, tokio or I/O; move such code up to `protocol/` or the caller. Higher layers must not be imported from lower ones.

In place now, in `.semgrep/core.yml`, and blocking: `core-is-pure` (S1), `direction-reduction` and `direction-protocol` (S2). CI loads the whole folder. The patterns in force are the ones in that file, and they differ from the draft below:
- `core-is-pure` also covers `std::os`, `socket2` and the print and `dbg!` macros.
- `direction-protocol` does not match `protocol::coordinator` and `protocol::worker`, because `protocol/` has a coordinator and a worker of its own.

The draft of 2026-12-25 planned them for a then new file `.semgrep/core.yml`, with no workflow changes. The draft was not run under semgrep. The YAML parses, the S1 and S2 patterns were run in Python and each matches a violating example, and hit counts come from the real files of that date. The draft, not the rules in force:

```yaml
rules:
  - id: s1-core-is-pure                       # rule 12: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: The core (net, reduction, partition, merge) has no async, no tokio and no I/O. Move this up to protocol/ or to the caller.
    paths:
      include: [relativist-core/src/net/, relativist-core/src/reduction/, relativist-core/src/partition/, relativist-core/src/merge/]
    pattern-either:
      - pattern-regex: (?m)^\s*(?:pub\s+)?use\s+(?:tokio|async_trait|futures)\b
      - pattern-regex: \btokio::(?:sync|net|fs|io|runtime|task|spawn)\b
      - pattern-regex: \basync\s+(?:fn|move|\{)|\.await\b
      - pattern-regex: \bstd::(?:fs|io|net|process|env|thread)\b
      - pattern-regex: \buse\s+std::\{[^}]*\b(?:fs|io|net|process|env|thread)\b

  - id: s2-direction-reduction                # rule 11: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: reduction/ must not import partition, merge, protocol, coordinator or worker.
    paths: { include: [relativist-core/src/reduction/] }
    pattern-regex: \bcrate::(?:\{[^;]*?\b)?(?:partition|merge|protocol|coordinator|worker)\b

  - id: s2-direction-protocol                 # rule 11: 0 hits today, tests included
    languages: [regex]
    severity: ERROR
    message: protocol/ must not import coordinator or worker.
    paths: { include: [relativist-core/src/protocol/] }
    pattern-regex: \bcrate::(?:\{[^;]*?\b)?(?:coordinator|worker)\b
```

**S3, direction for `net/`, `partition/`, `merge/`:** tests there import higher layers on purpose (raw matches 30, 17, 61; in production 2, 1, 0), so the rule must skip `#[cfg(test)]`. Try in this order:
1. semgrep in Rust mode with `pattern-not-inside` on the test module.
2. If that does not parse well, extend the existing `merge/internal/pure_core_guard.rs` to every core file.

The strongest answer is a separate crate for the core, where the compiler refuses the import; it is a larger change needing its own decision.

Check: semgrep `core-is-pure`, `direction-reduction` and `direction-protocol` in `.semgrep/core.yml` (in place, blocking); S3 direction rule still to be written.
