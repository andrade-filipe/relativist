# Relativist Knowledge Base

The KB holds what the code cannot say: why a design is the way it is, which constraints a change
must not break, and which promises other components rely on. The code and its tests remain the
source of truth for *behaviour*; a node never restates what a Rust signature or an existing test
already states. It replaces the retired Spec-Driven Development documents (`docs/specs/`).

## The five node types

| Type | Folder | Holds |
|------|--------|-------|
| concept | `concepts/` | What a thing is and why it exists. |
| contract | `contracts/` | The externally relied-on shape of an API or behaviour, with a minimal example. |
| invariant | `invariants/` | A property that must always hold: statement, why it matters, which tests check it. |
| decision | `decisions/` | A real choice between alternatives (context, options, outcome). |
| guide | `guides/` | How to do a recurring task. |

## Conventions

- One file per node at `<type>s/<kebab-slug>.md` (plural folder); the frontmatter `id` is `<type>/<kebab-slug>` (singular type), so `invariant/port-linearity` lives in `invariants/port-linearity.md`.
- Frontmatter fields (full definition in `_migration/SCHEMA.md`): `id`, `type`, `title`, `aliases`, `modules`, `verified_by`, `depends_on`, `status`.
- `aliases` keep retired IDs resolvable (`SPEC-02/R6`), so old code comments still lead somewhere.
- `verified_by` lists real tests as `path::test_name`. An empty list needs a `gap:` line in the body.
- Link other nodes by id, e.g. `[[invariant/port-linearity]]`. English only; keep nodes short.

## Adding a node

1. Copy the matching file from `_templates/` to the right folder and rename it.
2. Fill the frontmatter; check every `verified_by` entry exists (`grep -rn "fn test_name" <path>`).
3. Write the body: the *why* first, then only what the code cannot say.
4. If it replaces old material, add the retired ids to `aliases` and a row to `_migration/ledger.csv`.

`_migration/` records how the old specs were consumed (ledger, schema, pilot report).
