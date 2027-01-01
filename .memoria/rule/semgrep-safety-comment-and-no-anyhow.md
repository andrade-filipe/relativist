---
type: rule
description: "Partly out of date, open the note: Semgrep in `.semgrep/crates.yml` blocks any `unsafe {`, `unsafe impl` or `unsafe fn` without a `// SAFETY:` comment above it (drafted as S4), and `anyhow`/`eyre`/`color-eyre` in every `Cargo.toml` (drafted as S5)."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L144-L241" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
---
**Since the switch to `AGENTS.md`:** `ci.yml` and its `gate` job are gone, and `.semgrep/crates.yml` is loaded by the `semgrep` step of `./check.sh`, which `line / check` runs (check.sh:37-39, .github/workflows/pr.yml).

Every `unsafe` block says why it is sound; `relativist-core` and `relativist-cli` use `thiserror` enums, not `anyhow`.

In place now, in `.semgrep/crates.yml`; both rules block:

```yaml
  - id: unsafe-needs-safety-comment
    languages: [regex]
    severity: ERROR
    message: "Say why this unsafe code is sound, in a comment that starts with `// SAFETY:`, right above it."
    paths:
      include:
        - relativist-core/src/
        - relativist-cli/src/
    patterns:
      - pattern-regex: \bunsafe\s*\{|\bunsafe\s+(?:impl\b|fn\s+\w)
      # Attributes may stand in between, and rustfmt may leave `let x =` on a line of its own.
      - pattern-not-regex: //[/!]?\s*(?:SAFETY:|# Safety)[^\n]*\n(?:[ \t]*(?://|#\[)[^\n]*\n)*(?:[^\n;{}]*=[ \t]*\n)?[^\n]*?\bunsafe(?:\s*\{|\s+(?:impl\b|fn\s+\w))

  - id: no-anyhow
    languages: [regex]
    severity: ERROR
    message: Errors are thiserror enums. anyhow and eyre hide which error it was.
    paths:
      include:
        - Cargo.toml
    pattern-either:
      - pattern-regex: (?m)^\s*(?:anyhow|eyre|color-eyre)\s*[.=]
      - pattern-regex: (?m)^\s*\[[^\]\n]*dependencies\.(?:anyhow|eyre|color-eyre)\]
      - pattern-regex: \bpackage\s*=\s*"(?:anyhow|eyre|color-eyre)"
```

`no-anyhow` covers every `Cargo.toml`, not only those of the two crates.

The draft of 2026-12-25 was planned for `.semgrep/core.yml`, not run under semgrep; the patterns were run in Python and each matches a violating example. Its hit counts are from that date: the 1 `unsafe` hit was in `bench/memory_probe.rs`, where every `unsafe` block now has a `// SAFETY:` comment.

```yaml
  - id: s4-unsafe-needs-safety-comment        # rule 14: 1 hit today, fix it in the same PR
    languages: [regex]
    severity: ERROR
    message: Say why this unsafe block is sound, in a // SAFETY comment right above it.
    paths: { include: [relativist-core/src/, relativist-cli/src/] }
    patterns:
      - pattern-regex: \bunsafe\s*\{
      - pattern-not-regex: //\s*SAFETY:[^\n]*\n(?:[ \t]*//[^\n]*\n)*[^\n]*\bunsafe\s*\{

  - id: s5-no-anyhow                          # rule 16: 0 hits today
    languages: [regex]
    severity: ERROR
    message: Use a thiserror enum, not anyhow, in these crates.
    paths: { include: [relativist-core/Cargo.toml, relativist-cli/Cargo.toml] }
    pattern-regex: (?m)^\s*(?:anyhow|eyre|color-eyre)\b
```

Check: semgrep `unsafe-needs-safety-comment` and `no-anyhow` in `.semgrep/crates.yml`, loaded by the `gate` job of `ci.yml`.
