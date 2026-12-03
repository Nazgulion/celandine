//! Paired byte inputs and reusable-law Hellinger distance H(P,Q) costs.
#![allow(missing_docs)]
use celandine::{
    distribution::{ByteHistogram, Distribution},
    divergence::{hellinger_distance, hellinger_distance_distribution},
};
use criterion::{
    BenchmarkId, Criterion, SamplingMode, Throughput, criterion_group, criterion_main,
};
use std::{hint::black_box, time::Duration};

// Same paired shapes and xorshift64 seeds as the TV/Jensen–Shannon/KL benchmarks;
// `right` selects Q (the second argument).
fn input(size: usize, shape: &str, right: bool) -> Vec<u8> {
    let mut state = if right {
        0xfedc_ba98_7654_3210u64
    } else {
        0x1234_5678_9abc_def0u64
    };
    (0..size)
        .map(|i| match shape {
            "equal" => 0,
            "disjoint" => u8::from(right),
            "skewed" => u8::from(i % if right { 2 } else { 100 } == 0),
            "mixed" => {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 56) as u8
            }
            _ => unreachable!(),
        })
        .collect()
}

fn table(counts: [usize; 256]) -> Distribution {
    Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap())
}

fn benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("hellinger_bytes");
    group.sampling_mode(SamplingMode::Flat);
    for shape in ["equal", "disjoint", "skewed", "mixed"] {
        for size in [
            16, 64, 256, 1024, 4096, 16384, 65536, 1048576, 10485760, 104857600,
        ] {
            let p = input(size, shape, false);
            let q = input(size, shape, true);
            // Throughput counts the bytes read from BOTH inputs.
            group.throughput(Throughput::Bytes(2 * size as u64));
            group.bench_function(BenchmarkId::new(shape, size), |b| {
                b.iter(|| black_box(hellinger_distance(black_box(&p), black_box(&q)).unwrap()))
            });
        }
    }
    group.finish();

    let mut group = c.benchmark_group("hellinger_distribution");
    for shape in ["equal", "disjoint", "skewed", "mixed"] {
        let p = Distribution::from_bytes(&input(65536, shape, false));
        let q = Distribution::from_bytes(&input(65536, shape, true));
        group.bench_function(shape, |b| {
            b.iter(|| {
                black_box(hellinger_distance_distribution(black_box(&p), black_box(&q)).unwrap())
            })
        });
    }
    // Rare counts 1 vs 2 at a 2^64-1 total: two tiny-difference terms.
    let mut left = [0; 256];
    let mut right = [0; 256];
    (left[0], left[1]) = (usize::MAX - 1, 1);
    (right[0], right[1]) = (usize::MAX - 2, 2);
    let (p, q) = (table(left), table(right));
    group.bench_function("tiny_difference", |b| {
        b.iter(|| black_box(hellinger_distance_distribution(black_box(&p), black_box(&q)).unwrap()))
    });
    // Full support, every probability different: 256 square-root terms.
    let up = table(std::array::from_fn(|i| i + 1));
    let down = table(std::array::from_fn(|i| 256 - i));
    group.bench_function("full_support_ramp", |b| {
        b.iter(|| {
            black_box(hellinger_distance_distribution(black_box(&up), black_box(&down)).unwrap())
        })
    });
    group.finish();

    let mut group = c.benchmark_group("hellinger_edges");
    group.bench_function("empty", |b| {
        b.iter(|| black_box(hellinger_distance(black_box(b"AB"), black_box(b"")).unwrap_err()))
    });
    group.finish();
}

criterion_group! {name=benches;config=Criterion::default().sample_size(10).warm_up_time(Duration::from_millis(100)).measurement_time(Duration::from_millis(500));targets=benchmarks}
criterion_main!(benches);
