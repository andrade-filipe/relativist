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
