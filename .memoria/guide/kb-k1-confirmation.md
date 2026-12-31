---
type: guide
description: "Partly out of date, open the note: ADR 0001 planned an offline K1 proof: byte-identical double build, non-failing `kb check`, lychee anchor test and a tracey pilot spike; K1's xtask is in, CI now runs `kb check --strict`, and the tracey spike was deferred to K8."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L129-L177" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** There is no CI job `kb` any more: `cargo xtask kb check --strict` runs as the `kb` step of `./check.sh` (check.sh), which CI runs as `line / check` (.github/workflows/pr.yml).

K0 is confirmed when the ADR is merged. The K1 proof as ADR 0001 planned it, all offline:

```
cargo xtask kb build && cargo xtask kb build --out /tmp/kb2.json \
  && cmp target/kb/kb.json /tmp/kb2.json                       # deterministic: identical bytes
jq '{nodes: (.nodes|length), edges: (.edges|length)}' target/kb/kb.json
cargo xtask kb check                                           # report only: counts, orphans, dangling refs
lychee --offline --include-fragments 'docs/**/*.md'            # links and anchors (report-only in K1)
tracey query status && tracey query validate                   # spike on the M2 pilot cluster
```

Planned pass criteria: the build is byte-identical twice; `kb check` prints its report without failing CI; lychee resolves a known good local anchor and flags a seeded bad one; tracey reports the pilot's invariants as covered or uncovered with at least one `impl` and one `verify` found.

In place now (develop, 2026-12-26):
- `cargo xtask kb build` and `kb check` exist (#73). The `xtask` tests, which CI runs, assert that `kb.json` is byte-identical across runs.
- `kb check` without `--strict` still only reports, but the CI job `kb` runs `cargo xtask kb check --strict` and blocks: an error finding or a graph with no node fails it. Warnings only show.
- No workflow runs lychee. The W2 plan asked for its result in the K1 PR body.
- The tracey spike was not part of K1. The W2 plan (2026-12-19) records it as "spike deferred to K8 — ADR 0001 Confirmation for piece 3 not met in K1".

If lychee does not resolve local Markdown fragments, or tracey cannot be pinned reproducibly on GitHub Actions, a new ADR supersedes 0001 for that piece only. The text of ADR 0001 calls that ADR "0002", but the number now belongs to the release model (`docs/adr/0002-release-model.md`), so it needs another number.
