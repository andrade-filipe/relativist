---
type: rule
description: "Partly out of date, open the note: An ARG/DISC/REF ID is valid only if listed in the theory bridge; an absent ID hard-blocks the spec, and missing artifacts are never authored in Relativist."
sources: [{ resource: "90037db:docs/theory-bridge.md#L237-L265" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:40:03Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:40:03Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The theory bridge still indexes the IDs, but there is no sdd-pipeline orchestrator to hard-block a spec, and specs are reference rather than a per-change gate (CONTRIBUTING.md, "Specs and invariants").

- **Spec review:** before flagging "ARG-XXX is pending" or "unknown ARG", check the bridge. ARG-001 through ARG-006 were all CLOSED at last update; such a citation is valid, and only demand a link to the absolute path listed there. Flag an ID not listed as unresolved. Same for DISC/REF.
- **Spec writing:** copy the absolute path from the bridge into frontmatter under `Arguments consumed:`, `Discussions consumed:` or `References consumed:`. Never invent paths. If a needed artifact does not exist, record the gap in the spec's open questions and surface it through the TCC-root `debatedor` workflow; do not author it from Relativist.
- **Spec readiness (`sdd-pipeline` orchestrator):** all cited IDs must appear in the bridge. An absent one is a hard block; request an update from the TCC root before the spec advances.
- **Tasks and tests:** when verifying an invariant defended by an ARG, cite the ARG ID and absolute path in the description.
- **Coding, review, QA:** do not follow the paths; the bridge's one-paragraph summary is canonical for "what does the theory say?". Follow a path only to cite a specific premise (e.g. ARG-001 P4) in code comments or PRs. Comments explaining IC concepts cite ARG/REF IDs plus the bridge, not raw paths (maintainer preference).

The SDD pipeline was later replaced (see decision/rpi-replaced-sdd).
