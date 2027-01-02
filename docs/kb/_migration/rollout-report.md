# SDD migration rollout report

## Group 1 of 6: core (SPEC-00, 01, 04, 05)

Scope: `SPEC-00-glossary.md`, `SPEC-01-invariantes.md` without sections 3.1 and 3.3 (done in the pilot), `SPEC-04-partition.md`,
`SPEC-05-merge.md`. The old files were not touched.

### Items by fate

113 ledger rows. SPEC-04 and SPEC-05 have one row per `**R...**`; SPEC-01 one per D invariant, lettered sub-requirement and G1;
SPEC-00 one per term group.

| Fate | Count | SPEC-00 | SPEC-01 | SPEC-04 | SPEC-05 |
|------|-------|---------|---------|---------|---------|
| node | 8 | 0 | 6 | 2 | 0 |
| merged | 93 | 12 | 19 | 24 | 38 |
| test | 2 | 0 | 0 | 1 | 1 |
| dropped | 10 | 4 | 0 | 2 | 4 |

Nodes written: 24 (5 concepts, 6 contracts, 8 invariants, 5 decisions). Three pilot nodes gained a `SPEC-00` alias.

### Size

| | Words |
|---|---|
| Old in-scope text (SPEC-00, 04, 05 whole, SPEC-01 without 3.1 and 3.3) | 31,292 |
| New nodes, whole files | 4,450 |
| New nodes, body only | 3,573 |

Whole-file ratio: 14% of the words.

### Contradictions between text and code, resolved for the code

1. **Id ranges** (SPEC-04 R18): not `u32::MAX / n`; compact ranges from `next_id` of `max(100_000, 10 x next_id)`, the last to `u32::MAX`.
2. **Strategy** (SPEC-04 R22): "contiguous, round-robin" is contiguous chunks only.
3. **C2** (SPEC-04 R10): debug builds assert C1 and C3, not C2.
4. **Root** (SPEC-04 R28): only an agent-port root is propagated; a free-port root is invalid.
5. **`split` signature** (SPEC-04 R1): takes the net by value.
6. **Full normal-form scan** (SPEC-05 R41): debug builds only; there is no release switch.
7. **Metrics** (SPEC-05 R35a, R37): `index_rebuild_time_per_round` is declared and never filled; `local_redexes` is the number of
   interactions; there are more fields than listed.
8. **Local mode** (SPEC-00 7.18): runs the grid loop in process, with no `ChannelTransport`.
9. **Overhead ratio** (SPEC-00 9.6): `1 - compute / elapsed`, not a sum of named overhead phases.
10. **Isomorphism** (SPEC-00 6.12, SPEC-01 section 7): a backtracking matcher that keeps free-port ids, not BFS id canonicalisation
    with free-port renaming.
11. **Configurable invariant checks** (SPEC-01 section 7): the checks are tied to `debug_assertions`; there is no frequency setting.
12. **Streaming border ids** (SPEC-04 R12): no first-batch scan; ids start at 0 and skip the interface ids already seen.
13. **Erasure and borders** (SPEC-05 R6, R22): erasure does not remove a sentinel from the index, it moves it to a new ERA
    (SPEC-04 4.6 says the same), so it is not why a border would miss an end at merge.

### Judgement calls

- SPEC-00 encoding and wire-protocol terms are `dropped` to the code; the data and protocol groups distil their reasons.
- Lettered sub-requirements of the D invariants have their own rows and aliases, so comments that cite `D1a` still resolve.
- Streaming split, elastic membership and the delta protocol appear only where a core node needs them; their specs are later groups.

### Gaps in tests

- G1: most `test_g1_*` compare live-agent count and total interactions, not isomorphism.
- C2 has no assertion; split/merge identity has no property-based test over random nets.
- No test compares one step in a partition with the same step in the whole net.
- No test asserts `rounds(lenient) <= rounds(strict)`, or runs a non-terminating net into a non-zero `max_rounds`.
- No test measures the complexity claims.
- No test merges a plan where a border has a missing end.

## Verification

Done by a second agent that did not write the nodes, reading specs and code side by side.

- **False or overstated statements corrected:** streaming border-id numbering; the merge debug assertion on partition queues;
  the "free list with the empty slots" of a split; where a worker's new ids come from; what `compute_time_per_round` means over
  TCP; round counts of workload profiles B and C; the reach of the CON-CON partial self-reference and of the full scan.
- **Lost facts restored:** when a border can miss an end at merge and why erasure is not it; the free-port chain followed by the
  merge; the prototype's linear scan and its record with the central merge.
- **Gaps declared:** border with a missing end; split/merge round trips have no internal active pair; the isomorphism tests check
  the checker.

### Questions asked to the old text and to the nodes

A set of 72 questions, each with the facts a full answer must have, was written from the old specs and checked against the code by
another agent before any node of these groups existed. It is not in this repository, so that nobody answers from it. Each question
goes to a fresh session of Sonnet 5.6 that can only read one folder, the old specs or `docs/kb`; another session grades the answer
fact by fact without knowing the source. "Read" is the text the tools returned, in characters / 4.

This group, with the 8 questions about the nodes that existed before it:

| | Facts | Full answers | Read |
|---|---|---|---|
| Old specs | 55 of 58 | 17 of 20 | 136,864 |
| Nodes, final text | 55 of 58 | 17 of 20 | 50,188 |

- **Rule, set beforehand:** a question with a lost fact is asked twice more; the fact counts as lost when 2 of the 3 answers miss it.
- **Found this way:** why a saved reference can point to a removed agent, and why the coordinator must resolve borders. Both are
  back in the nodes. The nodes were corrected after seeing these answers, so the same questions prove less the second time.
- **One fact left out of both columns:** SPEC-05 says that erasure makes a border lose its end. The code moves that end to a new ERA
  agent, and the nodes say so.
- One run is one sample: between two runs over nearly the same text, one or two facts of 58 change sides.

## Group: protocol

Scope: `SPEC-06-wire-protocol.md`, `SPEC-17-transport-abstraction.md`, `SPEC-18-wire-format-v2.md`,
`SPEC-19-delta-protocol.md`. The old files were not touched.

### Items by fate

184 ledger rows, one per `**R...**` (SPEC-19's lettered ones included).

| Fate | Count | SPEC-06 | SPEC-17 | SPEC-18 | SPEC-19 |
|------|-------|---------|---------|---------|---------|
| node | 0 | 0 | 0 | 0 | 0 |
| merged | 164 | 36 | 38 | 34 | 56 |
| test | 2 | 0 | 0 | 2 | 0 |
| dropped | 18 | 7 | 6 | 5 | 0 |

Nodes written: 13 (1 concept, 4 contracts, 1 invariant, 7 decisions). `concept/agent-id-allocation` and
`contract/grid-metrics` gained aliases.

### Size

| | Words |
|---|---|
| Old in-scope text (four specs whole) | 33,303 |
| New nodes, whole files | 3,483 |
| New nodes, body only | 2,865 |

Whole-file ratio: 10% of the words.

### Contradictions between text and code, resolved for the code

1. **Checksum** (SPEC-06 R10): `crc32fast`, the IEEE CRC-32, not CRC32C.
2. **Frame limit** (SPEC-06 R9): 1 GiB, not 256 MiB.
3. **Registration** (SPEC-06 R2a): `Register` is required with or without a token.
4. **Collect timeout** (SPEC-06 R30): per worker, not per round.
5. **Failure** (SPEC-06 R25): no `Shutdown` is sent to the other workers.
6. **Nagle flag** (SPEC-17 R30): `--no-tcp-nodelay`.
7. **TLS** (SPEC-17 R8): not built.
8. **Compression threshold and zero-copy** (SPEC-18 R11, R23, R37): the flags are accepted and do not reach the send path.
9. **Protocol version** (SPEC-18 R28, SPEC-19 R37): 7.
10. **Delta mode** (SPEC-19): runs only in process; no command runs it. Borders are resolved from cached partitions
    (ADR 0004) and the variants are always compiled (ADR 0003).
11. **Coordinator-free rounds** (SPEC-19 R3-R7): only in `run_grid`, and no command turns them on.
12. **Mint echo** (SPEC-19 R24): one per new agent, not one per request.
13. **Streamed borders** (SPEC-19 R12b): the graph method has no caller in a run path.

`contract/net-serialization` (core) described the TCP frame as a 4-byte big-endian prefix; the verification corrected it to
point at [[contract/wire-frame]].

### Gaps in tests

- Delta mode: no property test over random nets, no per-round comparison of the border graph with a full merge, no network run.
- No test that the TCP coordinator applies the per-worker collect timeout or aborts on a lost worker.
- No test that socket buffer sizes or keepalive values match the configured numbers.
- Complexity and performance claims are not measured.

### Verification

Done by an agent that did not write the nodes. Fixed in the nodes: false or overstated sentences (rejection before any
wiring, one echo per request, in-memory backend only for tests, one extra round only for CON-DUP, streamed borders as if
wired, the stale TCP frame), lost reasons and limits (checksum over TCP, the HVM2 port encoding set aside, Pregel/Giraph,
the coordinator's partition cache, delta metrics not built), missing `gap:` and `verified_by` entries, and three ledger rows
that claimed a node that did not carry them.

Questions asked to the old text and to the nodes, by the method and the rule described in group 1:

| | Facts | Full answers | Read |
|---|---|---|---|
| Old specs | 35 of 36 | 11 of 12 | 65,623 |
| Nodes, first time | 31 of 36 | 8 of 12 | 20,341 |
| Nodes, final text of all six groups | 35 of 36 | 11 of 12 | 23,093 |

- **Found this way and put back:** that the checksum costs next to nothing, why unknown flag bits are refused, and that border changes go back to workers as deltas.
  The last row was measured after that, so it proves less than the first.

## Group: distribution

Scope: `SPEC-13-system-architecture.md`, `SPEC-15-distribution.md`, `SPEC-16-worker-daemon.md`, `SPEC-20-elastic-grid.md`,
`SPEC-24-wan-deployment.md`. The old files were not touched.

### Items by fate

220 ledger rows: one per `**R...**` requirement, and one for SPEC-20's mode matrix `M0`.

| Fate | Count | SPEC-13 | SPEC-15 | SPEC-16 | SPEC-20 | SPEC-24 |
|------|-------|---------|---------|---------|---------|---------|
| node | 0 | 0 | 0 | 0 | 0 | 0 |
| merged | 205 | 49 | 20 | 13 | 83 | 40 |
| test | 0 | 0 | 0 | 0 | 0 | 0 |
| dropped | 15 | 11 | 0 | 0 | 3 | 1 |

Nodes written: 13 (4 contracts, 9 decisions). Two core nodes gained `SPEC-13` aliases.

### Size

| | Words |
|---|---|
| Old in-scope text (five specs, whole) | 32,284 |
| New nodes, whole files | about 2,700 |
| New nodes, body only | about 2,150 |

Whole-file ratio: about 8% of the words.

### Contradictions between text and code, resolved for the code

1. **Crates** (SPEC-13 R5): a library, a CLI crate and `xtask`, not one crate.
2. **State machines** (SPEC-13 R19-R25): written and tested, not what drives the TCP coordinator or worker.
3. **Error classes** (SPEC-13 R18): no transient/fatal classification.
4. **Worker reduction** (SPEC-13 R26, R33): runs on the async task, not a blocking one.
5. **Transport trait** (SPEC-13 R28): connects and accepts; it does not send and receive messages.
6. **Local mode** (SPEC-13 R41a): `run_grid`, no channel transport. **JSON input** (R42): refused.
7. **Update** (SPEC-15 R19): installs into a per-user folder, wherever the running copy is.
8. **Install script** (SPEC-15 R9): on the Debian package path `INSTALL_DIR` has no effect.
9. **Daemon signals** (SPEC-16 R7, R9): Ctrl+C only, and not acted on during a reduction.
10. **Elastic grid** (SPEC-20): the shipped worker sends neither join nor leave; departure recovery, delta-mode elasticity, the
    initial-wait timer and the solo-to-grid switch are not built.
11. **WAN** (SPEC-24): nothing of it is built.

### Gaps in tests

- No test drives the solo loop or the join window of the real coordinator: the tests named for them copy the loop shape.
- Daemon signal handling and the two post-job delays are untested.
- Nothing tests the release workflow's asset names against what the installers ask for.

### Verification

Done by an agent that did not write the nodes, reading the five specs' nodes against the code. Fixed in place: false or
overstated sentences (dependency direction of the core, what a mid-run `Register` and a lost joiner do, what
`--elastic-departure` does, what `update` overwrites and which targets it names), lost reasons, limits and refused
alternatives (mostly SPEC-20 recovery and join, SPEC-24, pull-dispatch barrier), one test credited with more than it proves,
and the missing `M0` row. The word counts above are the author's, before these additions.

Questions asked to the old text and to the nodes, by the method and the rule described in group 1:

| | Facts | Full answers | Read |
|---|---|---|---|
| Old specs | 36 of 36 | 12 of 12 | 56,607 |
| Nodes, first time | 31 of 36 | 7 of 12 | 14,967 |
| Nodes, final text of all six groups | 36 of 36 | 12 of 12 | 14,721 |

- **Found this way and put back:** where side effects live, that the hybrid coordinator reduces on a blocking thread, that a started batch runs to its end, and that the relay must not read or cache payloads.
  The last row was measured after that, so it proves less than the first.

## Group: data

Scope: `SPEC-12` (user I/O), `SPEC-14` (encoding), `SPEC-21` (streaming), `SPEC-22` (arena), `SPEC-23` (compact memory),
`SPEC-27` (codec API). The old files were not touched.

### Items by fate

233 ledger rows, one per `**R...**`.

| Fate | Count | SPEC-12 | SPEC-14 | SPEC-21 | SPEC-22 | SPEC-23 | SPEC-27 |
|------|-------|---------|---------|---------|---------|---------|---------|
| node | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| merged | 208 | 51 | 26 | 39 | 35 | 27 | 30 |
| test | 8 | 6 | 0 | 1 | 1 | 0 | 0 |
| dropped | 17 | 8 | 2 | 4 | 2 | 0 | 1 |

Nodes written: 13 (1 concept, 6 contracts, 1 invariant, 5 decisions). Three existing nodes gained aliases.

### Size

| | Words |
|---|---|
| Old in-scope text (the six specs, whole) | 50,610 |
| New nodes, whole files | 3,565 |
| New nodes, body only | 2,861 |

Whole-file ratio: 7% of the words.

### Contradictions between text and code, resolved for the code

1. **JSON nets** (SPEC-12 R2): refused with a message; there is no `--input-format` override (R50).
2. **DSL validation** (SPEC-12 R11): the parser runs no invariant pass after parsing.
3. **CLI** (SPEC-12 R20 to R32, R44): no `--metrics` or `--max-interactions` on `reduce`; `inspect` prints counts and the raw
   queue length only; `generate` has no Church examples.
4. **`dual_tree(0)`** (SPEC-12 R39): no agents, not two.
5. **Church cap** (SPEC-14 R4): `encode_nat` panics above 1,000,000; 10,000 is the codec cap.
6. **Application ports** (SPEC-14): p1 is the result and p2 the argument, the reverse of the spec tables.
7. **Normal forms** (SPEC-14 R18): multiplication gives a shared form; exponentiation with exponent 2 or more is not decodable.
8. **Church codec output** (SPEC-27 R8): `result` only, no interaction count.
9. **Horner readback** (SPEC-27 R14'): exact only for constants, degree 1 with `a1 <= 1025` and degree 2 with `a2 == 1`.
10. **Pipeline** (SPEC-27 R23): with `--workers` the codec path runs the grid, not `reduce_all`.
11. **Streaming** (SPEC-21 R29, R29b): id ranges are not those of `split`; interface ids are skipped as they are observed.
12. **Auto dispatch** (SPEC-21 R34): pull whenever chunking is on. The TCP runtime does not dispatch by pull at all.
13. **Compact memory** (SPEC-23): not built.

### Judgement calls

- SPEC-23 is one decision node: nothing of it exists except a compact wire encoding of `PortRef`.
- The CLI streaming and dispatch flags are described as not changing how `coordinator` and `local` partition.
- `RecipeEncoder` is covered by one paragraph of the codec contract; recipes over the wire belong to the product group's subject.
- The bitmap free list and the Church `generate` examples are recorded as not built.

### Gaps in tests

- No test compares `inspect` output with the net it reads.
- The complexity claims of the arithmetic nets are untested.
- Pull dispatch is not tested between real processes.
- The readable envelope of Horner is checked on a subset; large inputs are only encoded and compared with the oracle.

### Verification

Done by an agent that did not write the nodes, reading the six specs against the code. Fixed in place:

- Sentences that claimed more than the code does (7): which streaming entry points apply the pending limit; which interface ids border
  ids skip; when the sparse build is chosen; how the default stream slices a net; which stream generators save memory; where the
  compact-memory saving comes from; which readback reports `NotNormalForm`.
- Lost reasons, refused alternatives, circumstances and limits (SPEC-12, 14, 21, 22, 23): added to seven nodes.
- One `verified_by` entry that proved no sentence of its node: removed.

Questions asked to the old text and to the nodes, by the method and the rule described in group 1:

| | Facts | Full answers | Read |
|---|---|---|---|
| Old specs | 36 of 36 | 12 of 12 | 84,353 |
| Nodes, first time | 32 of 36 | 8 of 12 | 20,538 |
| Nodes, final text of all six groups | 36 of 36 | 12 of 12 | 27,684 |

- **Found this way and put back:** the cost of the free list, the panic above the compact id limit, and that bad codec input returns an error.
  The last row was measured after that, so it proves less than the first.

## Group: ops

Scope: `SPEC-07-deployment.md`, `SPEC-08-test-strategy.md`, `SPEC-09-benchmarks.md`, `SPEC-10-security.md`,
`SPEC-11-observability.md`. The old files were not touched.

### Items by fate

256 ledger rows: one per `**R...**`, plus the `**T...**` test requirements of SPEC-10 and SPEC-11.

| Fate | Count | SPEC-07 | SPEC-08 | SPEC-09 | SPEC-10 | SPEC-11 |
|------|-------|---------|---------|---------|---------|---------|
| node | 0 | 0 | 0 | 0 | 0 | 0 |
| merged | 186 | 34 | 17 | 62 | 35 | 38 |
| test | 16 | 1 | 0 | 0 | 10 | 5 |
| dropped | 54 | 9 | 27 | 7 | 3 | 8 |

Nodes written: 18 (4 concepts, 7 contracts, 1 invariant, 5 decisions, 1 guide).

### Size

| | Words |
|---|---|
| Old in-scope text (the five specs, whole) | 40,772 |
| New nodes, whole files | 4,536 |
| New nodes, body only | 3,781 |

Whole-file ratio: 11% of the words.

### Contradictions between text and code, resolved for the code

1. **Subcommands** (SPEC-07 R1): more than seven.
2. **No subcommand** (SPEC-07 R6): the argument parser exits with 2, not 1.
3. **Exit codes** (SPEC-07 R43): file I/O errors are 2, not 1, except a CSV that `bench` can not write (1).
4. **Largest payload** (SPEC-07 R12): 1 GiB, not 256 MiB.
5. **Metrics port** (SPEC-07 R12, SPEC-11 R20): no default; no port opens without `--metrics-port`.
6. **Log format** (SPEC-11 R3): the default is text; there is no terminal detection, although the CLI help says there is.
7. **Log targets** (SPEC-11 R5): `relativist_core::...`, not `relativist::...`.
8. **Local mode** (SPEC-07 R20): partitions are reduced one after another; no rayon.
9. **Net formats** (SPEC-07 R22): commands pick `.bin` or `.ic` by extension (`decode` and codec `compute` are bincode only); `.json` is refused.
10. **CSV summary file** (SPEC-07 R29): not written by `--metrics`.
11. **Benchmark binary** (SPEC-09 R1): the `bench` subcommand; in every non-sequential mode it measures the in-process grid.
12. **Verifiers** (SPEC-09 R37, R17a): emptiness for `cascade_cross`, isomorphism alone, without decoding, for `church_add`.
13. **TLS** (SPEC-10 §3.4): flags refused, no handshake in any transport.
14. **Tree sum** (SPEC-09 R14, R15): Church addition, not the prototype's adder chain; the balanced variant builds the same net.
15. **One-worker runs** (SPEC-09 R22): the in-process grid skips split and merge.
16. **OpenTelemetry, spans, per-message series** (SPEC-11): not built.

### Judgement calls

- SPEC-08 unit-test tables are `dropped` to the module that holds the tests: the tests are the spec.
- Designs never built are one sentence in the node that would have held them, not a node each.
- SPEC-07 R19 (G1) is `dropped` to the core node instead of editing it.
- Generators (SPEC-07 R8, R32, R33) are left to the SPEC-12 group.

### Gaps in tests

- No random-net property test of confluence, split/merge identity or G1; no second reduction order; no D2 test.
- One ignored test compares a Docker run with a local one, by the decoded Horner value, not by isomorphism; no test shows `bench` halting on a wrong result.
- SPEC-08 rows dropped to a module are only partly covered there: no test for a border erased before merge (R16), for the
  linear-time ratio (R30) or for running `reduce` and `inspect` (R42).
- No test captures log output to check format or `RUST_LOG` override end to end.

### Verification

A second agent, which did not write the nodes, read them against the five specs and the code (2027-01-02). Fixed: false or
overstated sentences (the tree-sum benchmarks, what a one-worker run measures, the construction-memory sample and its streaming
gate, the live-agent watermark, the prototype's throughput, the parameters and arguments behind the CLI decision, the net-file
extensions, the Docker test gap, the metrics example); lost facts and reasons (TLS library and version, the rejected HMAC's cost,
pending-reference limit, sparse scope, checker after each step, efficiency); `verified_by` and ledger rows that claimed a test
that does not prove them. The SPEC-08 dropped rows were matched by script against the test names: most have an equivalent under
another name; the exceptions are under "Gaps in tests".

Questions asked to the old text and to the nodes, by the method and the rule described in group 1:

| | Facts | Full answers | Read |
|---|---|---|---|
| Old specs | 34 of 35 | 11 of 12 | 64,157 |
| Nodes, first time | 29 of 35 | 7 of 12 | 24,126 |
| Nodes, final text of all six groups | 34 of 35 | 11 of 12 | 29,144 |

- **Found this way and put back:** how timing variation is defined and that it only warns, where the token may be shown and when a worker sends it, why readiness is a flag, and that equal counts do not prove an equal net.
  The last row was measured after that, so it proves less than the first.
- **One fact left out of every row:** SPEC-07 asks for exit code 1 when the input file cannot be read. The code returns 2, with a test, and the
  node says so.
