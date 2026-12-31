---
type: idea
description: "Before going public, rotate and purge secrets from history first, add LICENSE before announcing, have SECURITY.md before outside contributors; README can follow."
serve_quando: ["I am about to make a private repository public and need a safe order for the fixes."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/readiness-aggregator.md#L28-L70" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:57Z" }
---
- proven-by: [check](../fonte/conferencia.md)

1. Secrets in git history: rotate them and rewrite history before going public.
2. LICENSE: add before any public announcement.
3. SECURITY.md: early, in place before adding external contributors.
4. README and CONTRIBUTING: can be iterated after going public.
