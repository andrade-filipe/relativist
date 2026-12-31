//! Criterion benchmarks over four product generators (SPEC-09, plan W2 E1).
//!
//! Each bench measures the **sequential full reduction** (`reduce_all`) of
//! `Benchmark::make_net(size)`. The net is built in the untimed setup of
//! `iter_batched`, so only the reduction is timed. Bench ids follow
//! `reduce/<generator>/<size>`.
//!
//! Guard against meaningless numbers: before timing, each case is reduced once
//! outside the timed loop and its `total_interactions` must be greater than
//! zero and equal a hard-coded constant. The interaction count of a net is
//! strategy-independent (invariant T7, SPEC-01), so the constant is stable; a
//! generator that silently changes shape fails here instead of producing a
//! fast, meaningless time.
//!
//! The four generators are chosen so the interaction count grows with size
//! (the Church-numeral generators `church_add`/`tree_sum` reduce in a constant
//! 6 interactions at any size, so they would not measure throughput).

use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};
use relativist_core::bench::benchmarks::dual_tree::DualTree;
use relativist_core::bench::benchmarks::ep_annihilation::EPAnnihilation;
use relativist_core::bench::benchmarks::erasure_propagation::ErasurePropagation;
use relativist_core::bench::benchmarks::mixed_net::MixedNet;
use relativist_core::bench::Benchmark;
use relativist_core::reduction::reduce_all;

/// One bench case: generator size and the known interaction count of its full
/// reduction.
struct Case {
    size: u32,
    interactions: u64,
}

/// Registers `reduce/<name>/<size>` for each case of one generator.
fn bench_generator<B: Benchmark>(c: &mut Criterion, name: &str, generator: &B, cases: &[Case]) {
    let mut group = c.benchmark_group(format!("reduce/{name}"));
    for case in cases {
        let size = case.size;

        // Outside the timed loop: the reduction must do the known amount of work.
        let mut probe = generator.make_net(size);
        let stats = reduce_all(&mut probe);
        assert!(
            stats.total_interactions > 0,
            "{name}/{size}: generator produced a net with no interactions"
        );
        assert_eq!(
            stats.total_interactions, case.interactions,
            "{name}/{size}: interaction count changed (T7: it must be stable)"
        );

        group.bench_with_input(BenchmarkId::from_parameter(size), &size, |b, &size| {
            b.iter_batched(
                || generator.make_net(size),
                // Return the net so Criterion drops it outside the timed region.
                |mut net| {
                    reduce_all(&mut net);
                    net
                },
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn reduce_benches(c: &mut Criterion) {
    let case = |size, interactions| Case { size, interactions };
    bench_generator(
        c,
        "dual_tree",
        &DualTree,
        &[case(10, 1_023), case(12, 4_095)],
    );
    bench_generator(
        c,
        "mixed_net",
        &MixedNet,
        &[case(1_000, 6_000), case(10_000, 60_000)],
    );
    bench_generator(
        c,
        "ep_annihilation",
        &EPAnnihilation,
        &[case(1_000, 1_000), case(10_000, 10_000)],
    );
    bench_generator(
        c,
        "erasure_propagation",
        &ErasurePropagation,
        &[case(1_000, 1_000), case(10_000, 10_000)],
    );
}

criterion_group!(benches, reduce_benches);
criterion_main!(benches);
