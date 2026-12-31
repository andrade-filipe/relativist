---
type: idea
description: "Fifteen analyses (AC-001..015) of the Haskell prototype, HVM2, HVM4, Optiscope, Bend and a bench suite record techniques for ports, memory, dispatch and work-stealing; they live outside the repository."
serve_quando: ["Reduction is too slow or memory-hungry and I want to see how other interaction-net runtimes handled ports, allocation or work-stealing."]
sources: [{ resource: "90037db:docs/theory-bridge.md#L184-L236" }]
generated: { by: author/claude-sonnet-5-6, at: "2026-12-31T04:00:00Z" }
verified: { by: reviewer/claude-sonnet-5-6, at: "2026-12-31T15:06:42Z" }
---
- proven-by: [check](../fonte/conferencia.md)

These are inspiration, not proof. They are on the author's local machine, in `C:\Users\Filipe\Desktop\TCC_interaction_combinators_for_grid_computing\biblioteca\analise-codigo\`. Each one extracts techniques and flags applicability to Relativist (SIM / NAO / PARCIAL / AVALIAR). `INDICE.md` there has the full technique catalogue and the Haskell to Rust type/pattern mapping.

**Haskell prototype** (historical; `codigo/grid_computing_interaction_combinators_prototype_v1/`)
- AC-001 IC.Core: reduction rules, redex bag, FreePort, budget.
- AC-002 IC.Partition: σ allocation, border map, split/merge.
- AC-003 IC.Protocol + IC.Network: TLV codec, TCP coordinator loop, ID remap.
- AC-004 IC.Grid + IC.TreeMapReduce: 5-phase coordinator, effective workers, CoV balance metric.
- AC-005 IC.Benchmark and results: BenchDef record, sequential baseline, EP/DualTree/Expansion generators.

**HVM2** (`codigo/higher_order_co/HVM2/`)
- AC-006 types and memory: port encoding, arena, RBag, GNet, TMem.
- AC-007 reduction engine: 8×8 dispatch table, atomic link with ownership, on-the-fly redex detection.
- AC-008 AST and compilation: FIDs, template+relocation injection.

**HVM4** (`codigo/higher_order_co/HVM4/`)
- AC-009 term and heap: 64-bit term encoding (SUB+TAG+EXT+VAL), unified heap, bump allocation, cache-line padding.
- AC-010 WNF evaluation and interactions: goto enter/apply state machine, frame reuse, one file per interaction.
- AC-011 threading: Chase-Lev deque, fork-join, static heap partitioning.

**Others** (under `codigo/higher_order_co/`)
- AC-012 `optiscope/`: Lévy-optimal reduction, pool allocator, native-pointer ports, Graphviz debug.
- AC-013 `Bend/`: binary-tree encoding, port-directed readback, vicious-cycle detection.
- AC-014 `bench/`: hrtime wall-clock, discover-configure-execute-display runner, timeline visualization.
- AC-015: cross-cutting synthesis comparing all of the above on 8 axes.
