---
type: decision
description: "Partly out of date, open the note: Proposed (draft): AGENTS.md drops what goes stale or a check covers, moves harness-specific agent material to .claude/agents/README.md, and adds five new items."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-24-agents-md-draft.md#L136-L178" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T15:39:06Z" }
verified: { by: reviewer/claude-opus-5-6, at: "2026-12-31T15:39:06Z" }
---
- proven-by: [check](../fonte/conferencia.md)

**Since the switch to `AGENTS.md`:** A different AGENTS.md is now in force and `.claude/` holds only `settings.json`, so there is no `.claude/agents/README.md` to hold the harness agent material (AGENTS.md, .claude/settings.json).

Draft proposal, not active. "Check n" = row of the rules-to-checks page.

| CLAUDE.md part (lines) | Becomes | Why |
|---|---|---|
| Overview (3-8) | shorter | the correctness claim matters more than the feature list; thesis reference is in the README |
| v1 frozen (12) | "Frozen"; check 1 | an agent must know before trying |
| v2 on develop, branching (13-14) | "How work leaves"; check 2 | check rejects a wrong branch; one line avoids a wasted PR |
| Test counts, 690 floor (15) | check 4 | prose numbers go stale; CI already runs 1734 |
| TDD (15, 116) | kept; checks 5, 6 report in part | a machine cannot see which came first |
| 28-spec list (16, 107) | docs | `docs/specs/README.md` has it; format retired |
| Benchmarks frozen (17, 110) | "Frozen"; check 25 | narrowed to `results/` so scripts can be repaired |
| Build/test commands (19-30) | kept, plus doctests and semgrep | what agents run most |
| Toolchain number (32) | dropped, file named | `rust-toolchain.toml` is the source (check 9) |
| Pre-push hook (33) | one line | nothing checks it is on (check 10) |
| Module tree (35-52) | three-row table, detail in docs | tree had wrong paths and missed three modules; `docs/architecture/modules.md` is complete |
| Dependency direction, pure core (54-57) | module map; checks 11, 12 | a design rule must be known before writing |
| No unwrap, unsafe, println!, anyhow (61-64) | checks 13–16, one line | the lint says it at the right moment |
| `pub(crate)` (65) | kept | no useful check yet (17) |
| Six derives (66) | stays only in `CODING_STANDARDS.md` | "where it makes sense" is judgement; 31 of 182 types follow the strict form |
| Newtype IDs (67) | not in draft; **awaits decision** (19) | the code does the opposite today |
| IC concept comments (68) | kept | only a reader can judge |
| RPI workflow and diagram (72-86) | one line; rest in `.claude/agents/README.md` | phases are for everyone; agent files and fresh contexts belong to one harness |
| Retired SDD pipeline, 12 agent names (88-90) | dropped | `docs/_archive/README.md` tells the history; folder is frozen |
| Agent table, "only implementer writes code" (92-98) | `.claude/agents/README.md`, which has it | agents exist in one harness only |
| Key files (100-111) | "Where the knowledge is" | adds `docs/kb/`, `docs/adr/`, `docs/current-phase.md`; roadmap, next steps, doc skills are in the catalog or `.claude/` |
| New features follow roadmap (117) | "How work arrives" | priorities now in issues and Projects (design §4, R1) |
| Living docs, cite invariant (118-119) | kept | reader-only (27, 28) |
| "No mandatory new spec per change" (119) | dropped | spec format retired; the issue is the spec |
| English only (107, 120) | half a line | check 29 is weak |

New in the draft, absent from `CLAUDE.md`: the stop rule, Definition of Ready, evidence in the PR, human merge, the knowledge base.
