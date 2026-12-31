---
type: guide
description: "`v1-feature-complete` (frozen `v0.10.0-bench` snapshot) is locked read-only, and a tag ruleset lets only the admin create, update or delete `v*` tags, so only the maintainer triggers releases."
sources: [{ resource: "90037db:docs/MAINTAINER-GITHUB-SETUP.md#L147-L201,L260-L281" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T14:57:40Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Lock the archive branch:

```bash
gh api -X PUT repos/andrade-filipe/relativist/branches/v1-feature-complete/protection --input - <<'JSON'
{ "required_status_checks": null, "enforce_admins": true, "required_pull_request_reviews": null,
  "restrictions": null, "lock_branch": true, "allow_force_pushes": false, "allow_deletions": false }
JSON
```

Protect release tags (which trigger `release.yml` and `docker.yml`), admin bypass only:

```bash
gh api -X POST repos/andrade-filipe/relativist/rulesets --input - <<'JSON'
{ "name": "Protect release tags (v*)", "target": "tag", "enforcement": "active",
  "bypass_actors": [ { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" } ],
  "conditions": { "ref_name": { "include": ["refs/tags/v*"], "exclude": [] } },
  "rules": [ {"type":"creation"}, {"type":"deletion"}, {"type":"update"}, {"type":"non_fast_forward"} ] }
JSON
```
