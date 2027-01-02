---
id: contract/net-file-formats
type: contract
title: "Net files: .bin, .ic and the extension rule"
aliases: [SPEC-12/R1, SPEC-12/R2, SPEC-12/R3, SPEC-12/R5, SPEC-12/R6, SPEC-12/R16, SPEC-12/R17, SPEC-12/R48, SPEC-12/R49, SPEC-12/R4, SPEC-12/R7, SPEC-12/R8, SPEC-12/R9, SPEC-12/R12, SPEC-12/R54, SPEC-12/R55, SPEC-12/R58, SPEC-12/R59, SPEC-12/R10, SPEC-12/R11, SPEC-12/R15, SPEC-12/R56, SPEC-12/R57]
modules: [relativist-core/src/io/]
verified_by:
  - relativist-core/src/io/mod.rs::test_bin_file_roundtrip
  - relativist-core/src/io/mod.rs::test_ic_file_roundtrip
  - relativist-core/src/io/mod.rs::test_load_unknown_extension
  - relativist-core/src/io/mod.rs::test_load_json_not_supported
  - relativist-core/src/io/text_dsl.rs::test_parse_p_aliases
  - relativist-core/src/io/text_dsl.rs::test_parse_era_aux_rejected
  - relativist-core/src/io/text_dsl.rs::test_parse_self_loop_rejected
  - relativist-core/src/io/text_dsl.rs::test_parse_free_to_free_rejected
  - relativist-core/src/io/text_dsl.rs::test_parse_duplicate_root_rejected
  - relativist-core/src/io/text_dsl.rs::test_parse_unknown_agent_rejected
  - relativist-core/src/io/text_dsl.rs::test_parse_duplicate_name_rejected
  - relativist-core/src/io/text_dsl.rs::test_format_roundtrip
depends_on: [contract/net-serialization]
status: current
---

The format is chosen by the file extension, for input and for output. There is no override flag.

| Extension | Format | For |
|---|---|---|
| `.bin` | the serialized `Net` ([[contract/net-serialization]]) | benchmarks and programs: fastest, smallest |
| `.ic` | text, one declaration per line | writing small nets by hand: documentation, tests, debugging |
| `.json` | **not built**: load and save return "JSON format not yet supported; use .bin or .ic" | interop, deferred because the evaluation did not need it |

Any other extension is an error. The `.ic` name avoids a generic `.txt`.

```text
# CON-DUP pair with four interface ports
agent c CON
agent d DUP
wire c.principal d.p0        # principal|p0, left|p1, right|p2
wire c.left free(0)
root c.principal             # at most one root line
```

- `#` starts a comment line; blank lines are ignored. Ids follow declaration order, from 0.
- Rejected with a line number: unknown keyword, symbol or agent name, a repeated agent name, an auxiliary port on an ERA, a wire
  from a port to itself, a `free(N)` to `free(M)` wire (the port array has no slot on either side), a second `root`.
- No `root` line means `root == None`. The parser also accepts `root free(0)`, which makes an invalid net
  ([[decision/explicit-root-field]]).
- Writing an `.ic` file and parsing it again gives the same structure; only names and ids may differ.
