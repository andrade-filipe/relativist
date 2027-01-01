---
type: guide
description: "M4 migrates the 26 non-pilot specs in 22 PRs (SPEC-04 first, to size the rest), each proving with `kb check --strict` and a counted `comm` that every requirement has a ledger row."
sources: [{ resource: "90037db:docs/superpowers/plans/2026-12-24-w3-first-harness-changes.md#L308-L352" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:03:32Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Class A in the plan (reason given in its phase note). Files: nodes in `docs/kb/`, rows in `ledger.csv`; the first PR extends the coverage rule in `SCHEMA.md`.

| Cluster | One PR each, spec (requirements) | PRs |
|---|---|---|
| core | 04 (29) · 05 (43) · 01 (D1–D6, G1) with 00 | 3 |
| protocol | 06 (43) · 17 (44) · 18 (41) · 19 (56) | 4 |
| distribution | 13 (60) · 15+16 (33) · 20 (70) · 24 (41) | 4 |
| data | 12 (65) · 14+27 (59) · 21 (44) · 22 (38) · 23 (27) | 5 |
| ops | 07 (44) · 08 (44) · 09 (69) · 10 (38) · 11 (41) | 5 |
| product | 25+26 (50) | 1 |

- Do SPEC-04 alone first and record its agent tokens; the maintainer then approves or resizes the rest.
- Each PR: nodes, one ledger row per requirement, links to real tests. If code and spec disagree, the code wins and the row says so. SPEC-00 has no numbered items: one row per section. Say what is not implemented.

Done when, per PR (SPEC-04 as example):
```bash
cargo xtask kb check --strict    # expected: "kb: ok nodes=N … errors=0 …", N higher than before the PR, exit 0
want() { grep -oE '\*\*R[0-9]+[a-z]*' docs/specs/SPEC-04-partition.md | tr -d '*' | sort -u; }
want | wc -l                     # expected: 29, the number in the table; anything else fails the PR, 0 above all
comm -23 <(want) <(awk -F, '$1=="SPEC-04"{print $2}' docs/kb/_migration/ledger.csv | sort -u)   # expected: no output
```
The count comes first because `comm` also prints nothing when the file name is wrong. On the pilot's SPEC-02 the count is 35 with nothing missing. SPEC-00 and SPEC-01 have no `**Rn**` items (`want` finds 0): before the migration starts, write the list by hand in the PR body, 7 items for SPEC-01 (D1–D6, G1) and one per section for SPEC-00 (13 `##` sections today), and compare the same two ways.

Per cluster: KB accuracy ≥ old accuracy with fewer tokens read, both in the PR body. The verifier reads every `dropped` row and a third of the nodes against the code.
