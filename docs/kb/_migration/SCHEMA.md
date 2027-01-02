# KB schema and migration ledger

## Node frontmatter (YAML, on every node)

| Field | Meaning |
|-------|---------|
| `id` | `<type>/<kebab-slug>`, e.g. `invariant/port-linearity`. The file is `docs/kb/<type>/<kebab-slug>.md`: the id equals the path under `docs/kb/` without `.md`. |
| `type` | `concept`, `contract`, `invariant`, `decision` or `guide`. |
| `title` | Short human title. |
| `aliases` | Retired ids this node replaces, written `SPEC-02/R6`, `SPEC-01/T1`, so old code comments still resolve. Every alias must be a ledger item whose fate is `node`, `merged` or `test`; an alias belongs to exactly one node. |
| `modules` | Source paths the node is about (files or directories). |
| `verified_by` | Tests as `path::test_name`, path relative to the repo root; each must exist (`fn test_name`). Required for contracts and invariants. Empty is allowed only with a `gap:` line in the body. |
| `depends_on` | Node ids this one builds on. |
| `status` | `current` (the only value in use so far). |

```yaml
---
id: invariant/port-linearity
type: invariant
title: Port linearity and bidirectional port array
aliases: [SPEC-01/T1, SPEC-01/I1, SPEC-02/R18]
modules: [relativist-core/src/net/]
verified_by:
  - relativist-core/src/net/debug.rs::test_adjacency_inconsistent_panics
depends_on: [concept/net-model]
status: current
---
```

## Ledger (`ledger.csv`)

One row per retired requirement or invariant. Columns: `spec,item,summary,fate,target,reason`.

| Column | Meaning |
|--------|---------|
| `spec` | The retired spec: `SPEC-00`, `SPEC-01`, ... |
| `item` | The old id inside that spec: `R6a`, `T1`, `I3'`, `D4b`; for the glossary (`SPEC-00`), a term-group slug such as `premises`. |
| `summary` | One line of what the old item said. |
| `fate` | `node`: the content lives in node `target`. `test`: the test `target` (`path::name`) is the spec; a node only links it. `merged`: folded with other items into node `target`. `dropped`: restates what the code or type system already says, or is obsolete. |
| `target` | Node id, or `path::test_name`, or (for `dropped`) the place that already says it. |
| `reason` | Required for `dropped` and `merged`; one sentence. Also used to record where the code overrides the old text. |

```csv
spec,item,summary,fate,target,reason
SPEC-02,R5,Agent has at least symbol and id,dropped,relativist-core/src/net/types.rs,The struct definition states it exactly.
SPEC-01,T1,every live port connected to exactly one other port,node,invariant/port-linearity,
```

Coverage rule: every `**R...**` of SPEC-02 to SPEC-05, every invariant of SPEC-01 (T, I, D and its lettered
sub-requirements, G1) and every term group of SPEC-00 has exactly one row; for `node` and `merged` the item is an
alias of the target node. The later groups follow the same rule: one row per `**R...**`
of each of their specs, and also one per numbered test requirement (`**T...**`) of SPEC-10 and SPEC-11. A `dropped` row is not an alias. A SPEC-00 term group is one numbered section or a set of neighbouring terms that share a fate.
