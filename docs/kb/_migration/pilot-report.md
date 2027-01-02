# SDD migration pilot report: net representation and reduction

Scope: all of `SPEC-02-net-representation.md` and `SPEC-03-reduction.md`, and `SPEC-01-invariantes.md` sections 3.1
(Layer T, T1-T7) and 3.3 (Layer I, I1-I7). Layer D was out of scope. The old files were not touched.

## Coverage and fates

75 items in `ledger.csv`: SPEC-02 35 (every `**R...**`), SPEC-03 26, SPEC-01 14 (T1-T7, I1, I2, I3', I4-I7).
Every item has exactly one row; every `node`/`merged`/`test` item is an alias of its target node.

| Fate | Count | SPEC-02 | SPEC-03 | SPEC-01 |
|------|-------|---------|---------|---------|
| node | 10 | 1 | 0 | 9 |
| merged | 52 | 24 | 23 | 5 |
| test | 6 | 6 | 0 | 0 |
| dropped | 7 | 4 | 3 | 0 |

Nodes written: 26 (4 concepts, 6 contracts, 10 invariants, 6 decisions, 0 guides; the specs contain no recurring task to
turn into a guide). Frontmatter, ids, aliases, links and every `verified_by` entry were checked mechanically (each test
`fn` exists at the cited path).

## Size

| | Words | Characters | Tokens (estimate = chars / 4) |
|---|---|---|---|
| Old in-scope text (SPEC-02 + SPEC-03 whole, SPEC-01 3.1 + 3.3) | 19,877 | 139,903 | about 35,000 |
| New nodes, whole files (frontmatter included), after the verification fix | 5,903 | 51,147 | about 12,800 |
| New nodes, body only, after the verification fix | 4,967 | 33,646 | about 8,400 |

**Measured with a real tokenizer** (2026-12-18, `tiktoken` `cl100k_base` / `o200k_base`, same two inputs: the old
in-scope text concatenated, and the new node files concatenated):

| | Words | Characters | Tokens cl100k_base | Tokens o200k_base |
|---|---|---|---|---|
| Old in-scope text | 19,877 | 139,861 | 37,013 | 36,951 |
| New nodes, whole files | 5,903 | 51,147 | 13,236 | 13,337 |
| Ratio | 30% | 37% | 36% | 36% |

These are OpenAI tokenizers used as an offline proxy (no API call); Claude's tokenizer differs in absolute counts, but
the ratio is what the migration targets.

Whole-file ratio: 30% of the words, 37% of the characters (before the verification fix: 5,477 words, 48,161 characters, 28% and 34%). The saving is real but smaller than the headline would suggest
because `verified_by` test lists (about 940 words of frontmatter) are new information the old specs did not carry. Token
figures are estimates (characters / 4), not tokenizer output. What was removed: the pseudocode and full Rust listings (the code is
the source), the Haskell prototype comparison tables, per-rule complexity tables, the byte-layout and size estimate of the
wire format, and the "references consumed" ceremony.

## Gaps (invariants and contracts the tests do not fully cover)

No invariant has an empty `verified_by`, but these have **no dedicated test** or a documented hole:

- **T3** (disjoint active pairs): no test; follows from T1. Listed tests are the T2 ones.
- **T4/T6/T7** (confluence, unique normal form, constant interaction count): no test varies the local reduction
  strategy. Evidence is only sequential-versus-grid equivalence (`test_g1_*`, `test_strict_bsp_g1_vs_sequential`).
- **I2** (reference validity): `assert_refs_valid` has no negative test (never shown to panic on a dangling ref).
- **I3'**: nothing tests that a recycled id is never reached through a stale queue entry or `PortRef`.
- **I5**: no test with a genuinely non-terminating net.
- **I6**: the "no port refers to an ERA aux slot" half is neither asserted nor tested.
- **T1/T5**: no test makes a rule leave a port dangling to prove the debug check catches it; no independent oracle for rule output.

## Spec contradictions resolved against the code (from the controller note)

1. **Root as `FreePort`?** SPEC-01 I7(c) allows it; SPEC-02 R6a forbids it. Code: `assert_root_consistent` panics on a
   `FreePort` root (`test_root_freeport_panics`), `Net::root` docs say the same. Resolved: forbidden. Residual: the text DSL
   parser `parse_ic` still accepts `root free(0)` (`test_parse_root_free_port`), producing a net that fails validation; recorded in `decision/explicit-root-field`.
2. **Which port may be the root exception?** SPEC-01 T1 allows any `p_root`; SPEC-02 R18a only the principal port. Code:
   `assert_adjacency_consistent` exempts only `p == 0` of the root agent, and `assert_root_consistent` demands `p == 0`.
   Resolved: principal port only (`invariant/root-port-consistency`, `invariant/port-linearity`).
3. **Id reuse.** SPEC-02 prose and pseudocode (type comment "never reused", `create_agent` just bumping `next_id`, section 4.8
   "bump-only counter", section 7.2) and SPEC-03 section 4.9 still describe monotonic ids. Code: `remove_agent` pushes a LIFO
   free list, `create_agent` pops it, with delta/streaming gates and protected tombstones. Resolved: recycling is the
   behaviour (`concept/agent-id-allocation`); I3' is uniqueness, not monotonicity. The CON-DUP rule may receive any mix of
   recycled and fresh ids.
4. **CON-DUP diagram.** The ASCII art in SPEC-03 4.1.4 is garbled; its "Detailed connections" list is correct.
   Checked against `interact_comm`: external `p.0-a.1`, `q.0-a.2`, `r.0-b.1`, `s.0-b.2`; internal `p.1-r.1`, `p.2-s.1`,
   `q.1-r.2`, `q.2-s.2`. The diagram was not carried over; the list is in `contract/interaction-rules`.

## Judgement calls a reviewer should check

1. **Id format versus folders.** The brief says `id` equals the path under `docs/kb/` without `.md` and gives
   `invariant/port-linearity` as an example, but the layout folders were plural (`invariants/`). I kept both literally: id was
   `<type>/<slug>`, file was `<type>s/<slug>.md`. **Resolved in review (M3, maintainer, 2026-12-18): folders are singular**,
   so the file is `<type>/<slug>.md` and the id equals the path. Links then resolve in any Markdown tool without a mapping.
2. **Self-loops, where the code goes beyond SPEC-03 R25.** The old text says a `link` touching a removed agent is a no-op.
   The code additionally detects an agent whose own aux ports are wired together (Church(0) identity): in annihilation it links the
   *other* agent's externals to each other (the guarded no-op would leave them dangling), and commutation/erasure have matching
   cases. I documented the code's behaviour in `contract/interaction-rules`. The "partial self-reference" case of R25 matches the code.
3. **R20 (assertions after every operation).** The code asserts invariants after each `reduce_step` and after merge, not after a partition
   is built nor after each `create_agent`/`connect`/`remove_agent`. I recorded the actual behaviour (`invariant/port-linearity`, ledger R20) rather than
   the requirement, and did not list per-operation checking as a gap to fix.
4. **Merging R3-R7 of SPEC-03 into one node, and T6/T7 into T4.** Five "rule preserves X" requirements became one invariant plus
   links; T6 and T7 are corollaries folded into `invariant/strong-confluence`. The cost is that a reader looking for "T7" lands in a
   node about confluence. Aliases keep the ids resolvable.
5. **What I dropped as restated, and what I kept as a test link.** Dropped: SPEC-02 R5, R15, R21, R27 and SPEC-03 R16, R21, R22
   (R27 is obsolete: the format is varint, not fixed-size). R1, R3, R15a, R15b, R16a, R16b are `test` rows because a named test
   already states the behaviour exactly; their aliases sit on `contract/net-types` and `contract/net-operations`, which list the tests.
   Complexity claims (SPEC-03 R20) are kept as one cost-model line and are not tested anywhere; if complexity matters, that is a bench question.
6. **Out-of-spec facts added from the code** because they are constraints a future change could break: the recycle policies and
   protected tombstones, `from_bytes` free-list validation, `ReductionStats` carrying both breakdowns, `reduce_n` returning stats (the
   old R14 says it returns a count), and `Net` carrying partition-only fields that are not serialized.

Also noted, not acted on: SPEC-02 R6 lists five fields while `Net` now has many more; `assert_next_id_valid` only checks live
slots against `next_id`, weaker than the "ever assigned" wording of I3'.

## Verification (M5 pilot)

- **Method.** 30 gold questions were written by a separate agent from the old specs, and answered once from the old specs and once from the KB.
- **Result before this fix.** Old specs 60/60; new KB 54/60. Tokens read to answer: about 35.9k (old) versus about 13.3k (KB), chars / 4 estimate.
- **The 6 lost facts and where they now live** (each checked against the code or the retired spec before writing):
  1. Step count: strong confluence is what makes the interaction count strategy-independent (T7), because every fork joins in one step; and P6, the premise that the project only works with terminating nets (what makes T6/T7 apply and why `reduce_n` exists): `invariant/strong-confluence.md`.
  2. A recycled id does not increment `next_id` (so `create_agent` may return an id below it): `invariant/agent-id-uniqueness.md` (also stated in `concept/agent-id-allocation.md`).
  3. Port array length is `agents.len() * 3` (arena and port array grow together in `create_agent`, `union`, sparse-to-dense; tests assert only `>=`): `contract/net-types.md`.
  4. `get_target` returns `DISCONNECTED` for an out-of-range index and for any `FreePort`; private `set_port` writes one direction and silently ignores `FreePort` and out-of-range, with three tests now in `verified_by`: `contract/net-operations.md`.
  5. The explicit root mirrors HVM2's `ROOT` sentinel (prior art): `decision/explicit-root-field.md`.
  6. Allowed versus forbidden debug assertions on created ids (allowed: `agents[new_id].is_some()`, `next_id > new_id`; forbidden: any monotonicity claim such as `new_id > old_max_id` or `new_id == next_id - 1`): `concept/agent-id-allocation.md`.
- **Caveat for the rollout.** Re-testing on the same 30 questions is contaminated (the fixes were written knowing which answers were lost), so it proves nothing. The M5 rollout uses fresh questions.

## M3 verdict

The maintainer was asked on 2027-01-02, in a working session, whether to retire these seven rows, which are repeated elsewhere or out
of date, and said yes. An agent recorded it the same day on
[issue #63](https://github.com/andrade-filipe/relativist/issues/63#issuecomment-8308864993), with the reason for each row.

- M3 verdict SPEC-02/R5: agreed, 2027-01-02
- M3 verdict SPEC-02/R15: agreed, 2027-01-02
- M3 verdict SPEC-02/R21: agreed, 2027-01-02
- M3 verdict SPEC-02/R27: agreed, 2027-01-02
- M3 verdict SPEC-03/R16: agreed, 2027-01-02
- M3 verdict SPEC-03/R21: agreed, 2027-01-02
- M3 verdict SPEC-03/R22: agreed, 2027-01-02
