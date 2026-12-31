---
type: fact
description: "Core mutation score was 76% (251 caught, 79 missed) against 90% line coverage on develop @ 65f4d08; the score must not drop."
sources: [{ resource: "90037db:docs/superpowers/specs/2026-12-17-padrao-profissional-design.md#L93-L143" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:04:49Z" }
---
- proven-by: [check](../fonte/conferencia.md)

Measured locally on 2026-12-17, `develop` @ `65f4d08`.

| Outcome | Count |
|---|---|
| caught | 251 |
| missed | 79 |
| unviable | 29 |
| timeout | 1 |
| score, caught / (caught + missed) | 76%, against 90% line coverage |
| wall time | 2 h 07 min, 360 mutants, `-j 2`, 4 cores (≈ 21 s per mutant) |

Survivors: `partition/streaming.rs` 22, `partition/types.rs` 11, `reduction/engine.rs` 9, `partition/remap.rs` 9, `partition/helpers.rs` 9, `partition/compact.rs` 8, `reduction/rules.rs` 7, `partition/split.rs` 4.

Patterns:
- Interaction counters in `reduce_n`/`reduce_border_once`: `+=` → `-=`/`*=` survive because no test asserts the stats.
- `&&` → `||` guards in `interact_anni`/`interact_eras` survive: an untested guard or an equivalent mutant, triage needed.
- Border-id arithmetic in `PartitionPlan::allocate_border_ids`.

The 79 survivors are the seed of test-hardening issues. The score is the number Q4 must not let drop.
