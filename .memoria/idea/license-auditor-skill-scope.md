---
type: idea
description: "Partly out of date, open the note: The license-and-attribution-auditor skill covers only Dimension 2 of open-source readiness: seven ordered criteria, a gap report, and no file change without human approval."
serve_quando: ["I need to check whether a repository is legally ready to publish and want to know which audit to run and what it leaves out."]
sources: [{ resource: "90037db:.claude/skills/license-and-attribution-auditor/SKILL.md#L1-L26,L27-L65,L260-L279" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:38:20Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:38:20Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** The skill at `.claude/skills/license-and-attribution-auditor/SKILL.md` is no longer in the tree, where `.claude/` holds only `settings.json` (.claude/settings.json), so its criteria stand as knowledge but it cannot be run from there.

`.claude/skills/license-and-attribution-auditor/SKILL.md` applies the Fogel / opensource.guide discipline as a deterministic checklist, run in order. Each criterion gets a verdict, evidence, severity and prioritized remediation. It is model-, provider- and IDE-agnostic.

Use it before a first public release, when adding a dependency, when choosing DCO, CLA or nothing, when considering a license change, or when building or reviewing a CI license-compliance gate.

Not covered:
- Secrets and git-history hygiene (Dimension 3): secrets-and-history-hygiene reviewer.
- Governance documents and CI (Dimension 4): security-ci-governance reviewer.
- README and CONTRIBUTING completeness: docs-completeness reviewer.

Sources:
- REF-0201: Karl Fogel, *Producing Open Source Software*, 2nd ed. 2017 (CC BY-SA), mainly Ch. 2 "Getting Started" and Ch. 9 "Legal Matters". Techniques: `license-selection-by-reciprocity-intent`, `apply-license-canonically`, `never-write-your-own-license`, `contributor-provenance-tracking`, `license-choice`, `contributor-agreement-choice`.
- REF-0202: GitHub `opensource.guide`, 2016–present (CC BY), guide "The Legal Side of Open Source". Techniques: `public-repo-licensed-corrective`, `license-selection-by-intent`, `copyright-holder-audit-for-relicensing`.
- Both sources corroborate all seven load-bearing claims.

Source files, as linked relative to the skill file:
- `../../research/articles/catalog/fact-sheets/REF-0201_2017-open-source-fogel-producing-open-source-software.md`
- `../../research/articles/catalog/fact-sheets/REF-0202_opensource-guide-github-open-source-readiness.md`
- `../../research/concepts/open-source-readiness.md`, § Dimension 2 — License & Attribution (the consolidation)

Skill metadata: tier `technique`, task_class `decision-coherent`, skill_contract `technique-evaluable`, emitted by `marketplace-generator-sonnet` on 2026-06-25. Its target scenario `../../framework/scenarios/prd-completeness/scenario.md` is only the closest available decision-coherent fit (see `badges-draft.yaml` `stage5_observations` for the imperfect fit and a scenario-seeding recommendation).
