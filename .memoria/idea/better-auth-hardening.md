---
type: idea
description: "Better Auth hardening (32+ character secret, rate limits, CSRF, trusted origins, cookies, audit hooks) is web-only: it does not harden Relativist's TCP auth and has no issue or PR templates."
serve_quando: ["A web app using Better Auth needs hardening against brute force, CSRF or session theft, or an access-control review wants a checklist from one."]
sources: [{ resource: "90037db:.claude/skills/auth-hardening-best-practices/SKILL.md#L7-L134" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:03Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

The readiness pack's security-ci reviewer cites this skill for access-control hardening (`dot-claude/open-source-readiness/agents/security-ci-reviewer.md`). The readiness-remediator also cites it for issue and PR template patterns, which it does not contain (`dot-claude/open-source-readiness/agents/readiness-remediator.md`).

**Secret** (`betterAuth({ secret })`)
- Lookup order: `options.secret`, `BETTER_AUTH_SECRET`, `AUTH_SECRET`.
- Default or placeholder secrets are rejected in production; warns under 32 characters or 120 bits of entropy.
- Generate with `openssl rand -base64 32`; never commit it.

**Rate limiting** (`rateLimit`)
- All endpoints, on by default in production: `window: 10` seconds, `max: 100`.
- Sensitive endpoints default to 3 requests per 10 s.
- Override per path, e.g. `customRules: { "/api/auth/sign-in/email": { window: 60, max: 5 } }`.

**CSRF and origins**
- Layers: origin header validation, Fetch Metadata checks, first-login protection. Keep `advanced.disableCSRFCheck: false` (default).
- Set `baseURL` (HTTPS) and `trustedOrigins` against unauthorized redirects and origin-based attacks.

**Sessions and cookies**
- Configure `expiresIn` and `updateAge`.
- Defaults: `secure: true` (production), `httpOnly: true`, `sameSite: "lax"`.
- `cookieCache` with `strategy: "jwe"` keeps session data encrypted in cookies.

**Audit logging**
- Use `databaseHooks` for session creation, email changes and account linking, e.g. `user.update.after({ data, oldData })` logging `user.email_changed` when the email differs.

**Checklist:** strong secret, HTTPS `baseURL`, rate limiting on, CSRF on, audit logging of critical events.

Sidecars: `composition.yaml` (provenance), `badges-draft.yaml` (compliance badges, architect sign-off pending).
