---
type: idea
description: "The Dim 4 audit reviewer is read-only, isolated, capped at 10 steps, and covers private security reporting, dependency monitoring, templates, branch protection, CI, governance and org compliance; its auth skill targets Better Auth, with TypeScript examples."
serve_quando: ["A repository is about to be opened to outsiders and needs its security, CI and governance gaps found before the first vulnerability report or dispute."]
sources: [{ resource: "90037db:.claude/open-source-readiness/agents/security-ci-reviewer.md#L1-L30,L122-L129" }, { resource: "90037db:.claude/skills/auth-hardening-best-practices/SKILL.md#L1-L6" }]
generated: { by: author/claude-opus-5-6, at: "2026-12-31T15:21:16Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:29:07Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Agent name: `security-ci-reviewer`, Dimension 4 (Security & CI/Governance).

**Audits:** SECURITY.md plus a private reporting channel; dependency vulnerability monitoring; issue/PR templates; branch protection; a minimal CI gate; written-down governance; a company compliance checklist (for org-originated projects).

**Design**
- Receives only the repo path and its own prompt, isolated from the other reviewers; reads only security and governance files.
- 4 tools, no write access; empty irreversible-action list.
- Fixed checklist, `step_budget: 10`, stops on `all_checklist_items_evaluated || step_count >= step_budget`; escalation `halt-and-report`.
- Select `task-scoped-injection`, compress `none-bounded-task`, isolate `none-single-thread`.
- Writes to the path the orchestrator gives: `{dimension, repo_path, findings[], summary}`; replay by `trace-driven-eval-rerun` on that YAML.
- Skills: `auth-hardening-best-practices` and `stride-threat-modeling`.

**Pitfall:** `auth-hardening-best-practices` (MIT) is written for Better Auth deployments (auth secrets, rate limiting, CSRF, sessions, audit logging, brute force). The code examples in the body of `.claude/skills/auth-hardening-best-practices/SKILL.md` are TypeScript (`ts` blocks importing `better-auth`). Inference, not stated by the skill or the reviewer: its Better Auth settings do not carry over directly to this Rust project.
