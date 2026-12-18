---
title: Decision log — professional AI-era engineering standard (Relativist as the pilot)
date: 2026-12-17
status: decided
audience: [maintainer]
---

# Decision log, 2026-12-17

The maintainer wants to stop building software with AI in an amateur way and adopt the practices and tools
that professional teams use. Relativist is the pilot: it is where the tools are learned, and it gets equipped
to keep going as an open-source project. The plan is in `2026-12-17-padrao-profissional-design.md`.

Premises set by the maintainer:
1. There is no one recipe for every project. The goal is to extract protocols, general rules and good
   practices for projects in the AI era; each project picks its own tools.
2. There is no harness progress without benchmarks and evals. They are mandatory.

| ROUND | QUESTION | RECOMMENDED | ANSWER |
|---|---|---|---|
| R1 | Where does the central upstream (cards, tasks, planning) of the maintainer's own projects live | GitHub Projects (issues per repo + one user-level Project aggregating all) | **GitHub Projects** |
| R2 | Who pays for harness eval runs | Subscription via headless CLI | **Other:** "it depends on the case". More than one agent harness is in use, and more may come, so benches and evals must be harness- and model-agnostic. → the task set is neutral, each harness/model plugs in through an adapter, and cost is decided per run |
| R3 | AI PR reviewer | CodeRabbit (public repos) + PR-Agent (private repos, own key) | **CodeRabbit + PR-Agent** |
| R4 | Where the executable standard lives (reusable workflows, templates, configs) | `andrade-filipe/.github` repo | **`andrade-filipe/.github`** |
| R5 | Measure a local baseline of Relativist overnight | Yes, local, open tools only | **Yes** |
| R6 (2026-12-17, morning) | What happens to the SDD corpus (29 specs, 1,044 requirements, 1,146 archived files) | — (raised by the maintainer) | **Retire SDD**: it grows context, is verbose and expensive in tokens. Consume the specs into Knowledge Base nodes and discard the old format from the live tree (history keeps it) |
| R7 (2026-12-17, morning) | List the tools Relativist will use | — (raised by the maintainer) | Appendix A of the design |
| D1 (2026-12-18, 18:30 BRT) | Personal account or a free organization | Stay personal | **Stay personal**. Revisit only if merge queue, an App-owned Project automation or org-wide rulesets become necessary |
| D2 (2026-12-18, 18:31 BRT) | Agent identity | Machine account (D1 = personal) | **Machine account**: agent PRs come from it, the maintainer reviews and merges without an admin bypass. The maintainer creates the account |
| D3 (2026-12-18, 18:30 BRT) | Publish `andrade-filipe/.github` (public) | Publish after a content check | **Publish public** after a check that nothing from employers or private projects is in it |
| D4 (2026-12-18, 18:25 BRT) | Install CodeRabbit on Relativist | — | **Yes** |
| B1 (2026-12-18, 18:30 BRT) | bincode 2 unmaintained (RUSTSEC-2025-0141, issue #38) | Accept with expiry | **Accept** with the `deny.toml` exception; re-review by 2027-03-17 |
| B2 (2026-12-18, 18:30 BRT) | Publish to crates.io (irreversible) | Not now; decide in W6 | **Not now**: `publish = false` stays; the question returns in W6 (release) |

Calls made by the planner (the maintainer may override): the plan lives on the branch
`docs/padrao-profissional` (no PR, `main` and `develop` untouched); merge stays human, and autonomy grows
per change class only with eval evidence; Markdown in the repo is the knowledge source, a generated graph
serves agents over MCP, and Starlight renders the same files for humans.
