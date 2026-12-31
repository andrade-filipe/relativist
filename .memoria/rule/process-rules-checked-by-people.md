---
type: rule
description: "Partly out of date, open the note: Research-Plan-Implement (mandatory only until 2026-12), implementer-only writes, roadmap, spec citation, living docs and English are mostly checked by people, not CI; only the `docs/kb/` graph is blocked by CI."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L57-L73" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:38:26Z" }
---
**Since the switch to `AGENTS.md`:** The kb check now runs as the `kb` step of `./check.sh` rather than a `ci.yml` job, the RPI checkbox and agent files are gone, and a model reviewer (`line / review`) reads each PR except those from forks, which wait for the maintainer (`check.sh`, `.github/PULL_REQUEST_TEMPLATE.md`, `CONTRIBUTING.md` "Review").

[ran] means the command was run for the source page, `docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md`; [not run] proofs were skipped because, as that page's introduction to its table says, cargo and semgrep were out of bounds while a benchmark was running.

- **Research → Plan → Implement in fresh contexts** (CLAUDE.md L72-83, L118): only a PR template checkbox. Not machine-checkable (a way of working); the contributor checks.
  - This was the mandatory way of working until 2026-12; the RPI pipeline is no longer mandatory.
- **Only `implementer` writes code** (L98): `researcher.md:4` and `planner.md:4` list no Edit or Write tool, but both have Bash. No CI check; if kept, a harness hook denying writes to those two (proof not run). One harness only, low value: the PR is reviewed whoever wrote it.
- **Features follow the roadmap** (L117): `intake.yml` checks issue form, not priority. Not machine-checkable; the maintainer checks when labelling `agent-ready`.
- **Cite the spec or invariant touched; no new spec per change** (L107, L119): not machine-checkable; reviewer and PR template. K8 will cover that each invariant has a test.
- **Update living docs** (L82, L118): the `kb` job (`ci.yml:121-150`) runs `cargo xtask kb check --strict` on `docs/kb/` only, and blocks through the aggregator: an error finding fails it, and so does a graph with no node; warnings only show. On 2026-12-24 the job (then `ci.yml:107-129`) only reported and exited 0, and `--strict` was planned for when K2 lands. Still planned: an offline `lychee` link check, informative first and then required. A broken `depends_on` id makes `--strict` exit 1 [not run; documented in `xtask/README.md`]. Nobody can check that a doc should have changed; the reviewer does.
- **Specs and code in English** (L107, L120): nothing. Informative semgrep regex for accented Portuguese letters in `.rs`; finds `encoding/recipe.rs:6` and `:345` ("mínimo") and one test string in `xtask` [ran]. Misses unaccented Portuguese, flags names; last in the queue.

Check: `cargo xtask kb check --strict` runs in CI and blocks; `lychee` and the English regex are still to be written.
