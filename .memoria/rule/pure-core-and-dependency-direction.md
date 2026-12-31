---
type: rule
description: "Core stays pure and dependencies go `net <- reduction <- partition <- merge <- protocol <- coordinator/worker`, which was broken in 3 places on 2026-12-24; semgrep blocks on purity and on the direction of `reduction/` and `protocol/`, not yet on that of `net/`, `partition/` and `merge/`."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L36-L56" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:20:26Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:09Z" }
---
- proven-by: [check](../fonte/conferencia.md)

[ran] means the command was run for the source page; [not run] proofs were skipped because cargo and semgrep were out of bounds while a benchmark was running.

- **Direction** (CLAUDE.md L54-55): on 2026-12-24, only two unit tests scanning `use` lines of two files (`merge/border_graph.rs:1978`, `merge/border_resolver.rs:2898`). Broken in 3 places. The plan (required, merge-blocking layer) was S2 for `reduction/` and `protocol/` at once; S3 for the rest after the 3 fixes, which move code between modules. S2 is in place as of 2026-12-26: rules `direction-reduction` and `direction-protocol` in `.semgrep/core.yml`, which block in CI. S3 is not: some files of `net/`, `partition/` and `merge/` still import a higher layer. S3 must skip test code. Proof planned for S2: `use crate::merge::GridConfig;` in `reduction/mod.rs` → 1 semgrep finding, exit 1 [not run; regex found 0 on 2026-12-24: ran].
- **Purity** (L57): no async, tokio or I/O. Same two tests; a third, `partition/streaming.rs:2053`, checks nothing (contradiction 7 in the source page). S1 (required) is in place as of 2026-12-26: rule `core-is-pure` in `.semgrep/core.yml`, over the four core folders, tests included. Proof planned for S1: `async fn probe() {}` in `net/mod.rs` → 1 finding, exit 1 [not run; 0 on 2026-12-24, tests included: ran]. A regex does not see I/O behind a helper in another module, and clock reads are not covered (contradiction 6).

Check: S1 and S2 run in CI from `.semgrep/core.yml` and block; S3 (written out in the source page) is still to be added.
