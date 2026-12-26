//! Integration tests for TASK-0606 — SparseNet bench path for `dual_tree`
//! (D-011 Phase D-1, P1).
//!
//! These tests exercise the full bench-suite path with
//! `representation = NetRepresentation::Sparse` for `dual_tree`, validating:
//!
//! - **AC-1**: sparse path is gated to `BenchmarkId::DualTree` only.
//! - **AC-2**: sparse-construction → `to_dense` → reduction produces a
//!   graph-isomorphic result vs the dense path.
//! - **AC-3**: how many bytes each form holds. It asked for a sparse peak
//!   `< 80%` of dense on `dual_tree`, which does not hold (see IT-0606-04).
//! - **AC-4**: reduction-phase trace (interaction count, terminal agent
//!   count) is identical between sparse and dense paths.
//!
//! Spec authority:
//! - SPEC-22 R12 — sparse-net path.
//! - SPEC-09 R18a..R18g, R37c — Tier 3 metrics + construction isomorphism
//!   (commit `82b2d27`).
//! - SPEC-01 G1 — graph-isomorphism invariant.
//!
//! See `docs/tests/TASK-0606-tests.md` for the full test specification.

use relativist_core::bench::isomorphism::nets_isomorphic;
use relativist_core::bench::suite::{
    build_input_net_from_suite, get_benchmark, run_benchmark_suite,
};
use relativist_core::bench::{
    BenchmarkId, BenchmarkSuiteConfig, Mode, NetRepresentation,
    RecyclePolicy as BenchRecyclePolicy, DEFAULT_BENCH_MAX_PENDING_LIFETIME,
};
use relativist_core::io::generators::{dual_tree, dual_tree_sparse};
use relativist_core::net::{Agent, Net, PortRef, SparseNet, Symbol};
use relativist_core::reduction::reduce_all;
use std::collections::HashMap;
use std::mem::size_of;

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

/// Build a minimal `BenchmarkSuiteConfig` for a single (benchmark, size,
/// representation) tuple. Sequential mode keeps the run fast and removes
/// grid-side variance from the equation — what we want here is bit-stable
/// sparse-vs-dense comparison through the construction path.
fn make_suite_config(
    bench_id: BenchmarkId,
    size: u32,
    representation: NetRepresentation,
) -> BenchmarkSuiteConfig {
    BenchmarkSuiteConfig {
        benchmarks: vec![bench_id],
        sizes: Some(vec![size]),
        workers: vec![],
        mode: Mode::Sequential,
        warmup_runs: 0,
        repetitions: 1,
        csv_detail_path: None,
        csv_rounds_path: None,
        csv_summary_path: None,
        max_rounds: None,
        strict_bsp: false,
        skip_g1: false,
        chunk_size: None,
        max_pending_lifetime: DEFAULT_BENCH_MAX_PENDING_LIFETIME,
        recycle_policy: BenchRecyclePolicy::DisableUnderDelta,
        representation,
        sparse_construction_memory_csv_path: None,
    }
}

/// Build the input net via the production bench-suite path AND fully reduce
/// it. Returns `(reduced_net, total_interactions)`.
fn build_and_reduce(
    bench_id: BenchmarkId,
    size: u32,
    representation: NetRepresentation,
) -> (relativist_core::net::Net, u64) {
    let bench = get_benchmark(bench_id);
    let cfg = make_suite_config(bench_id, size, representation);
    let mut net = build_input_net_from_suite(&cfg, bench.as_ref(), size, 1)
        .expect("TASK-0606: build_input_net_from_suite must succeed for the configured bench/size");
    let stats = reduce_all(&mut net);
    (net, stats.total_interactions)
}

// ---------------------------------------------------------------------------
// IT-0606-02 — small-size end-to-end isomorphism
// ---------------------------------------------------------------------------

/// IT-0606-02 — Small-size sparse-vs-dense end-to-end check.
///
/// Per TEST-SPEC-0606: configure two suite-driven runs (Dense and Sparse) at
/// `dual_tree(size=5)` (depth 5 ⇒ 62 live CON agents — small enough that the
/// O(N!) `nets_isomorphic` backtracking is tractable in CI). After reduction,
/// both nets MUST be graph-isomorphic and reach the same total-interaction
/// count.
///
/// Note on size choice: the test-spec wrote `sizes = [500]` but `dual_tree`
/// takes a **depth**, not an agent count, so `size=500` would mean depth=500,
/// which is intractable. The harness's `default_sizes` for `dual_tree` are
/// `[4, 6, 8, 10, 12, 14]`. Depth 5 is chosen here as the small-fast witness.
#[test]
fn isomorphism_at_dual_tree_small_size() {
    let depth = 5u32;
    let (dense_net, dense_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Dense);
    let (sparse_net, sparse_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Sparse);

    assert_eq!(
        dense_interactions, sparse_interactions,
        "IT-0606-02: dense vs sparse interaction counts must match at depth={}",
        depth
    );
    assert_eq!(
        dense_net.count_live_agents(),
        sparse_net.count_live_agents(),
        "IT-0606-02: final agent count must match (dense_live={}, sparse_live={})",
        dense_net.count_live_agents(),
        sparse_net.count_live_agents()
    );
    assert!(
        nets_isomorphic(&dense_net, &sparse_net),
        "IT-0606-02: post-reduction dense and sparse nets must be graph-isomorphic (G1 / SPEC-01)"
    );
}

// ---------------------------------------------------------------------------
// IT-0606-03 — production-target-size isomorphism
// ---------------------------------------------------------------------------

/// IT-0606-03 — Production-size sparse-vs-dense end-to-end check.
///
/// Per TEST-SPEC-0606 the target is `dual_tree(5000)`. As above, `size` is
/// the **depth**; depth 5000 is impossible. Per the bench `default_sizes`
/// ([4, 6, 8, 10, 12, 14]) we use depth 12 here as the at-target witness:
/// depth 12 gives ~8k CON agents per tree (~16k total — large enough to
/// scale-test id renumbering and allocator pressure during reduction)
/// while keeping the reduction tractable in CI (depth 14 took ~3 min in
/// debug). IT-0606-04 also uses depth 12.
///
/// Note on isomorphism: `dual_tree` reduces to the **empty** net (every CON
/// pair annihilates). At this depth, the post-reduction net has 0 live
/// agents (the harness's existing dual_tree benchmark verifies this).
/// `nets_isomorphic` on two empty nets is trivially true. The interaction
/// count comparison is the load-bearing assertion at this scale (catches
/// scaling-only bugs in id renumbering / allocator pressure).
#[test]
fn isomorphism_at_dual_tree_5000() {
    let depth = 12u32;
    let (dense_net, dense_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Dense);
    let (sparse_net, sparse_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Sparse);

    assert_eq!(
        dense_interactions, sparse_interactions,
        "IT-0606-03: dense vs sparse interaction counts must match at depth={}",
        depth
    );
    assert_eq!(
        dense_net.count_live_agents(),
        sparse_net.count_live_agents(),
        "IT-0606-03: final agent count must match (depth={})",
        depth
    );
    assert!(
        nets_isomorphic(&dense_net, &sparse_net),
        "IT-0606-03: post-reduction dense and sparse nets must be graph-isomorphic at depth={}",
        depth
    );
}

// ---------------------------------------------------------------------------
// IT-0606-04 — what each form costs, in bytes
// ---------------------------------------------------------------------------

/// Bytes that the arena of a dense net holds: one slot per id ever used, live or not.
fn dense_bytes(net: &Net) -> usize {
    net.agents.capacity() * size_of::<Option<Agent>>() + net.ports.capacity() * size_of::<PortRef>()
}

/// Bytes that the maps of a sparse net hold. The standard map fills up to 7/8 of its buckets and
/// keeps one control byte for each.
fn sparse_bytes(net: &SparseNet) -> usize {
    fn map<K, V>(map: &HashMap<K, V>) -> usize {
        map.capacity() * 8 / 7 * (size_of::<(K, V)>() + 1)
    }
    map(&net.agents) + map(&net.ports)
}

/// IT-0606-04 — the sparse form is the larger one on `dual_tree` and the smaller one on a net
/// with many removed agents.
///
/// SPEC-09 asked for less than 80% of the dense memory on `dual_tree`. That does not hold:
/// `dual_tree` removes no agent, so the arena has no empty slot to save. The process peak
/// (`VmHWM`) hid it, because the sparse path converts to a dense net before the probe (#85).
/// The sizes come from the nets themselves, so the result does not depend on the machine.
#[test]
fn sparse_form_is_larger_without_holes_and_smaller_with_them() {
    let dense = dense_bytes(&dual_tree(12));
    let sparse = sparse_bytes(&dual_tree_sparse(12));
    assert!(
        sparse > dense,
        "IT-0606-04: no holes: sparse={sparse} dense={dense}"
    );

    // One agent in eight stays.
    let mut holed = Net::new();
    let mut packed = SparseNet::new();
    for id in 0..8192u32 {
        assert_eq!(holed.create_agent(Symbol::Con), id);
        let keep = id % 8 == 0;
        if keep {
            packed.create_agent_at(id, Symbol::Con);
        }
        for port in 0..3u8 {
            let free = PortRef::FreePort(id * 3 + u32::from(port));
            holed.connect(PortRef::AgentPort(id, port), free);
            if keep {
                packed.connect(PortRef::AgentPort(id, port), free);
            }
        }
    }
    for id in (0..8192u32).filter(|id| id % 8 != 0) {
        holed.remove_agent(id);
    }
    assert_eq!(holed.count_live_agents(), packed.count_live_agents());

    let dense = dense_bytes(&holed);
    let sparse = sparse_bytes(&packed);
    assert!(
        sparse * 100 < dense * 80,
        "IT-0606-04: seven holes in eight: sparse={sparse} dense={dense}"
    );
}

/// IT-0606-04b — where the two forms cost the same, in arena slots per live agent.
///
/// It depends on how full the maps are, so it is a band and not one number: below 2.5 slots the
/// dense form is always the smaller one, above 4.4 the sparse form is. For agents with three
/// connected ports, from 512 to 4096 of them, which covers every fill level of the maps.
#[test]
fn break_even_is_between_two_and_a_half_and_four_and_a_half_slots() {
    let slot = size_of::<Option<Agent>>() + 3 * size_of::<PortRef>();
    let mut net = SparseNet::new();
    let (mut lowest, mut highest) = (f64::MAX, 0f64);
    for id in 0..4096u32 {
        net.create_agent_at(id, Symbol::Con);
        for port in 0..3u8 {
            let free = PortRef::FreePort(id * 3 + u32::from(port));
            net.connect(PortRef::AgentPort(id, port), free);
        }
        let live = id as usize + 1;
        if live >= 512 {
            let slots = sparse_bytes(&net) as f64 / (slot * live) as f64;
            lowest = lowest.min(slots);
            highest = highest.max(slots);
        }
    }
    assert!((2.5..2.6).contains(&lowest), "lowest={lowest}");
    assert!((4.3..4.4).contains(&highest), "highest={highest}");
}

// ---------------------------------------------------------------------------
// IT-0606-05 — reduction-phase results identical
// ---------------------------------------------------------------------------

/// IT-0606-05 — Reduction-phase results identical sparse vs dense.
///
/// Stronger version of IT-0606-02/03: locks the **interaction count**, not
/// just the structural isomorphism of the final net. This catches a sparse
/// path that produces a structurally equivalent net with a different
/// reduction order (e.g., due to redex-queue ordering being affected by
/// `to_dense`'s id renumbering). Such a divergence would invalidate
/// invariant comparisons in Phase F-2.
#[test]
fn reduction_phase_results_identical_sparse_vs_dense() {
    let depth = 8u32; // mid-range — exercises non-trivial trace without the depth-14 cost
    let (dense_net, dense_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Dense);
    let (sparse_net, sparse_interactions) =
        build_and_reduce(BenchmarkId::DualTree, depth, NetRepresentation::Sparse);

    // Reduction terminates in both cases (no infinite loop).
    // (Implicitly true: `reduce_all` is total. The assertion here is that
    // we got matching counts.)

    // Total interaction count must match exactly.
    assert_eq!(
        dense_interactions, sparse_interactions,
        "IT-0606-05: total_interactions must match exactly (depth={})",
        depth
    );

    // Final net identical structurally.
    assert_eq!(
        dense_net.count_live_agents(),
        sparse_net.count_live_agents(),
        "IT-0606-05: final live-agent count must match (depth={})",
        depth
    );

    assert!(
        nets_isomorphic(&dense_net, &sparse_net),
        "IT-0606-05: final reduced nets must be graph-isomorphic (depth={})",
        depth
    );
}

// ---------------------------------------------------------------------------
// IT-0606-06 — sparse path gated to dual_tree only (Behavior A: hard error)
// ---------------------------------------------------------------------------

/// IT-0606-06 — Sparse path is gated to `BenchmarkId::DualTree` only.
///
/// **Behavior A (chosen by the developer per dispatch).** The bench harness
/// returns an explicit error rather than silently falling back to dense for
/// non-`dual_tree` benchmarks under `representation = Sparse`. Rationale:
/// silent fallback would produce a row whose `representation=sparse`
/// column misrepresents the actual measurement, contaminating downstream
/// CSV analysis. An explicit error forces the operator to fix the typo or
/// add explicit support for the new benchmark.
///
/// The error is currently surfaced via `Result<_, String>` from
/// `build_input_net_from_suite`. The test asserts the call returns `Err`
/// and that the message mentions both the benchmark id and the
/// `representation=sparse` directive (so the operator can diagnose).
#[test]
fn sparse_path_only_supports_dual_tree_other_benches_unsupported() {
    let bench = get_benchmark(BenchmarkId::EPAnnihilation);
    let cfg = make_suite_config(BenchmarkId::EPAnnihilation, 100, NetRepresentation::Sparse);
    let result = build_input_net_from_suite(&cfg, bench.as_ref(), 100, 1);

    assert!(
        result.is_err(),
        "IT-0606-06 (Behavior A): EPAnnihilation under representation=Sparse must return Err"
    );
    let err = result.unwrap_err();
    assert!(
        err.contains("ep_annihilation"),
        "IT-0606-06: error must mention the benchmark id ('ep_annihilation'); got: {err}"
    );
    assert!(
        err.contains("sparse"),
        "IT-0606-06: error must mention 'sparse' to help the operator diagnose; got: {err}"
    );

    // Sanity: the same benchmark under representation=Dense must succeed.
    let cfg_dense = make_suite_config(BenchmarkId::EPAnnihilation, 100, NetRepresentation::Dense);
    let result_dense = build_input_net_from_suite(&cfg_dense, bench.as_ref(), 100, 1);
    assert!(
        result_dense.is_ok(),
        "IT-0606-06: EPAnnihilation under representation=Dense must still succeed"
    );

    // Suite-level: the full `run_benchmark_suite` must propagate the error
    // (it should NOT silently downgrade to dense and emit a contaminated row).
    let suite_result = run_benchmark_suite(&cfg);
    assert!(
        suite_result.is_err(),
        "IT-0606-06: run_benchmark_suite must propagate the unsupported-representation error"
    );
}
