//! Pointwise mutual information: paired-input and reusable-law query costs.
#![allow(missing_docs)]
#[path = "support/joint_input.rs"]
mod joint_input;
use celandine::{
    distribution::joint_probabilities,
    information::{pointwise_mutual_information, pointwise_mutual_information_distribution},
};
use criterion::{
    BenchmarkId, Criterion, SamplingMode, Throughput, criterion_group, criterion_main,
};
use std::{hint::black_box, time::Duration};

// The first aligned pair is always observed, so every nonempty query is defined.
fn first_pair(x: &[u8], y: &[u8]) -> (u8, u8) {
    (x[0], y[0])
}

fn two_by_two(cells: [usize; 4]) -> (Vec<u8>, Vec<u8>) {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for (i, &c) in cells.iter().enumerate() {
        x.extend(std::iter::repeat_n((i / 2) as u8, c));
        y.extend(std::iter::repeat_n((i % 2) as u8, c));
    }
    (x, y)
}

fn benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group("pointwise_bytes");
    group.sampling_mode(SamplingMode::Flat);
    for shape in ["constant", "uniform", "skewed", "mixed"] {
        for size in [
            16, 64, 256, 1024, 4096, 16384, 65536, 1048576, 10485760, 104857600,
        ] {
            let (x, y) = joint_input::input(size, shape);
            let pair = first_pair(&x, &y);
            group.throughput(Throughput::Bytes(2 * size as u64));
            group.bench_function(BenchmarkId::new(shape, size), |b| {
                b.iter(|| {
                    black_box(
                        pointwise_mutual_information(black_box(&x), black_box(&y), black_box(pair))
                            .unwrap(),
                    )
                })
            });
        }
    }
    group.finish();
    let mut group = c.benchmark_group("pointwise_reuse");
    for shape in ["constant", "uniform", "skewed", "mixed"] {
        let (x, y) = joint_input::input(65536, shape);
        let pair = first_pair(&x, &y);
        let d = joint_probabilities(&x, &y).unwrap();
        group.bench_function(BenchmarkId::new(shape, 65536), |b| {
            b.iter(|| {
                black_box(
                    pointwise_mutual_information_distribution(black_box(&d), black_box(pair))
                        .unwrap(),
                )
            })
        });
    }
    // Both bytes observed but never together: negative infinity.
    let (x, y) = two_by_two([4, 0, 0, 4]);
    let d = joint_probabilities(&x, &y).unwrap();
    group.bench_function(BenchmarkId::new("absent_pair", 8), |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information_distribution(black_box(&d), black_box((0, 1)))
                    .unwrap(),
            )
        })
    });
    // ad - bc = 1 with k = 2^16: c*N and c_x*c_y differ by one.
    let k = 1 << 16;
    let (x, y) = two_by_two([k + 1, k, k + 2, k + 1]);
    let d = joint_probabilities(&x, &y).unwrap();
    group.bench_function(BenchmarkId::new("near_independent", x.len()), |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information_distribution(black_box(&d), black_box((0, 0)))
                    .unwrap(),
            )
        })
    });
    let x: Vec<u8> = (0..65536).map(|i| i as u8).collect();
    let d = joint_probabilities(&x, &x).unwrap();
    group.bench_function(BenchmarkId::new("diagonal", 65536), |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information_distribution(black_box(&d), black_box((7, 7)))
                    .unwrap(),
            )
        })
    });
    // Byte 2 never occurs in the skewed first input: UnobservedSymbol.
    let (x, y) = joint_input::input(65536, "skewed");
    let d = joint_probabilities(&x, &y).unwrap();
    group.bench_function(BenchmarkId::new("unobserved", 65536), |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information_distribution(black_box(&d), black_box((2, 0)))
                    .unwrap_err(),
            )
        })
    });
    group.finish();
    let mut group = c.benchmark_group("pointwise_edges");
    group.bench_function("empty", |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information(black_box(b""), black_box(b""), black_box((0, 0)))
                    .unwrap_err(),
            )
        })
    });
    group.bench_function("unequal", |b| {
        b.iter(|| {
            black_box(
                pointwise_mutual_information(black_box(b"AB"), black_box(b"X"), black_box((0, 0)))
                    .unwrap_err(),
            )
        })
    });
    group.finish();
}
criterion_group! {name=benches;config=Criterion::default().sample_size(10).warm_up_time(Duration::from_millis(100)).measurement_time(Duration::from_millis(500));targets=benchmarks}
criterion_main!(benches);
