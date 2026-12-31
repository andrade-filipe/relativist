---
type: decision
description: "The human site is Starlight with the `starlight-llms-txt` and `starlight-links-validator` plugins."
sources: [{ resource: "90037db:docs/adr/0001-kb-graph-adopt-or-build.md#L90-L128" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:09:25Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:24:08Z" }
---
- proven-by: [check](../fonte/conferencia.md)

ADR 0001, piece 5; slice K3. Starlight was already chosen (design §7.6); the ADR only confirms plugins, so Starlight, llms.txt and link validation are not code we own. The site still has a little code of its own: `site/scripts/sync-kb.mjs` (with its test), which turns `docs/kb` into Starlight content, and `site/src/content.config.ts`.

- `starlight-llms-txt` 0.12.0: peers `astro ^7`, `@astrojs/starlight >=0.41.0`.
- `starlight-links-validator` 0.27.2: peers `astro >=7.2.10`, `@astrojs/starlight >=0.42.0`.
- Both MIT, released within 3 months of 2026-12-18, compatible with Starlight 0.43.3.
- Pagefind search is the Starlight default per its docs (not re-verified).
