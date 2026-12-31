# Relativist Knowledge Base

The KB holds what the code cannot say: why a design is the way it is, which constraints a change
must not break, and which promises other components rely on. The code and its tests remain the
source of truth for *behaviour*; a node never restates what a Rust signature or an existing test
already states. It replaces the retired Spec-Driven Development documents (`docs/specs/`).

## The five node types

| Type | Folder | Holds |
|------|--------|-------|
| concept | `concept/` | What a thing is and why it exists. |
| contract | `contract/` | The externally relied-on shape of an API or behaviour, with a minimal example. |
| invariant | `invariant/` | A property that must always hold: statement, why it matters, which tests check it. |
| decision | `decision/` | A real choice between alternatives (context, options, outcome). |
| guide | `guide/` | How to do a recurring task. |

## Conventions

- One file per node at `<type>/<kebab-slug>.md`; the frontmatter `id` is the same path without `.md`, so `invariant/port-linearity` lives in `invariant/port-linearity.md`. Because id equals path, a `[[invariant/port-linearity]]` link resolves in any Markdown tool (Obsidian, GitHub, an external KB reader) with no id-to-path mapping.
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
