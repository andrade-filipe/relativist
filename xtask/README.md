# xtask

Repository tooling, run as `cargo xtask <command>` (alias in `.cargo/config.toml`). Not shipped:
`default-members` leaves it out of `cargo build --release`.

```text
cargo xtask kb build [--root docs/kb] [--repo-root <git toplevel>] [--out target/kb/kb.json]
cargo xtask kb check [--root docs/kb] [--repo-root <git toplevel>] [--format text|json] [--strict]
```

`kb check` prints findings `{level, rule, file, line, message}` and ends with
`kb: <status> nodes=<n> edges=<m> errors=<e> warnings=<w>`. Report mode exits 0 whatever it finds;
`--strict` exits 1 when an error finding exists; exit 2 means the tool itself failed. An `empty` graph has no
finding, so it exits 0 even with `--strict`: read the status too. CI runs `--strict` and refuses a graph with no node.
Rules and node format: `docs/kb/_migration/SCHEMA.md`, `docs/kb/_schema/node.schema.json`,
`docs/adr/0001-kb-graph-adopt-or-build.md`.

## kb.json contract

`kb build` writes this file for an external graph tool. Same tree, same bytes: no timestamps, no
machine paths, every list sorted. Keys appear in this order.

```json
{
  "schema_version": 1,
  "status": "ok",
  "counts": { "nodes": 5, "edges": 17, "excluded": 0, "errors": 0, "warnings": 0 },
  "excluded": [],
  "nodes": [ { "id": "invariant/beta", "type": "invariant", "title": "...", "path": "docs/kb/invariant/beta.md",
               "aliases": [], "modules": [], "verified_by": [], "depends_on": [], "status": "current", "gap": false } ],
  "edges": [ { "from": "contract/delta", "kind": "depends_on", "to": "invariant/beta",
               "file": "docs/kb/contract/delta.md", "line": 8, "provenance": "declared" } ],
  "external": [ "code:src/lib.rs", "test:src/lib.rs::test_beta_holds" ]
}
```

**`schema_version`**: integer, 1. Changes only when a field is removed or changes meaning.

**`status`**: read it before trusting the graph.

| status | meaning |
|---|---|
| `ok` | every node file is valid (`excluded` is empty) and there is no error finding. Warnings do not count. |
| `partial` | at least one node file was excluded, or at least one error finding exists. The graph is what could be built; `kb check --format json` has the findings. |
| `empty` | no node file under the root (missing root, or only README/templates). `nodes` and `edges` are empty. |
| `error` | the tool failed (exit 2). Written so that an older `kb.json` cannot keep saying `ok`; `error` holds the message and every list is empty. |

**`counts`**: `nodes` and `edges` are the lengths of the arrays; `excluded` is the length of `excluded`;
`errors` and `warnings` count all findings (including `template` and `ledger-*`), not only node ones.

**`excluded`**: `[{path, reason}]` sorted by path. `path` is the file, relative to `--repo-root`.
`reason` is the sorted, comma separated list of rules that rejected it: `schema` (bad or missing
frontmatter, wrong field), `id-path-mismatch`, `duplicate-id`. An excluded node is not in `nodes`, and
no edge starts or ends at it.

**`nodes`**: sorted by `id`. `id` equals the path under the root without `.md`. `path` is the file relative to
`--repo-root`. `gap` is true when the body has a line starting `gap:` at column 0. `aliases`, `modules`,
`verified_by` are as written in the frontmatter. `depends_on` is **derived from `edges`**: only
dependencies that resolve to a node (a dangling or self id is a finding, not an edge, so it is not listed
here). `verified_by` and `modules` list exactly the sources of the `verifies` and `implements` edges
of that node (a test that does not exist still has its edge, and a `verified-by-missing-fn` finding).

**`edges`**: `{from, kind, to, file, line, provenance}`, sorted by (from, kind, to, file, line), exact duplicates
removed. `file:line` is where the edge is written. Lines of frontmatter edges come from scanning the
frontmatter text (YAML gives no spans); in a flow list (`modules: [a, b]`) every item gets the line of the key;
a missing field is line 1.

| kind | direction | provenance | written as |
|---|---|---|---|
| `depends_on` | node -> node it depends on | `declared` | frontmatter `depends_on` |
| `links_to` | node -> linked node | `extracted` | wikilink in the body: `[[id]]`, `[[id\|label]]`, `[[id#anchor]]`; not inside code spans or fenced blocks; an alias resolves to the node that owns it; self links make no edge |
| `verifies` | test -> node | `declared` | frontmatter `verified_by`, endpoint `test:<path>::<name>` |
| `implements` | code path -> node | `declared` | frontmatter `modules`, endpoint `code:<path>` |

Direction is "who points at whom" for `depends_on` and `links_to` (consumer to dependency) but
"provider to node" for `verifies` and `implements`.

**`external`**: every edge endpoint that is not an id in `nodes`, sorted and unique: `test:<path>::<name>`
(a test function, path relative to the repo root) and `code:<path>` (a source file, or a directory when
it ends in `/`). They are references, not nodes: a graph tool that needs both ends of an edge to exist
creates one vertex per `external` entry and tells it apart by the `test:` / `code:` prefix.

**`error`**: present only with status `error`.
