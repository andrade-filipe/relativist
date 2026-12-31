---
type: fact
description: "As of 2026-12-24 `CLAUDE.md` is stale on specs, module map and priorities, and a few pointers elsewhere (`docs/ROADMAP.md`, `.claudeignore`) miss their targets."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-claude-md-rules-to-checks.md#L268-L301" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:54Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:54Z" }
status: deprecated
superseded_by: "../fact/agents-md-is-the-one-page.md"
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** CLAUDE.md only imports AGENTS.md, so its stale spec, module-map and priority lines are gone, GOVERNANCE.md points to `docs/roadmap.md`, and `.claude/agents/` and `.claudeignore` are no longer in the tree (CLAUDE.md, AGENTS.md, GOVERNANCE.md).

- **Specs:** `CLAUDE.md:16` and `:107` present 28 live specs, but `docs/specs/README.md` says the format is retired and being migrated. `CLAUDE.md` mentions neither `docs/kb/` nor `docs/current-phase.md`.
- **Module map:** `CLAUDE.md:37-52` shows one `src/` with `main.rs`. The code is in `relativist-core/src/` and `relativist-cli/src/main.rs`. The map omits `coordinator.rs`, `worker.rs` and `commands.rs`. It calls `security/` and `observability/` feature-gated; only TLS and the metrics modules are.
- **Priorities:** `CLAUDE.md:117` says the roadmap file sets them; the design (§4, R1) says GitHub Issues and Projects do.
- `GOVERNANCE.md:14` and `.claude/agents/researcher.md:19` point to `docs/ROADMAP.md`; the file is `docs/roadmap.md`.
- `.claudeignore` names `docs/*/archive/**`, which does not cover `docs/_archive/` (slice H3).
