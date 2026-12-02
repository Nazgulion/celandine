//! Self-information and surprisal: byte-input, reusable-law and scalar costs.
#![allow(missing_docs)]
use celandine::{
    distribution::{ByteHistogram, Distribution},
    information::{self_information, surprisal},
};
use criterion::{
    BenchmarkId, Criterion, SamplingMode, Throughput, criterion_group, criterion_main,
};
use std::{hint::black_box, time::Duration};

// Same shapes and xorshift64 parameters as the other single-input benchmarks.
fn input(size: usize, shape: &str) -> Vec<u8> {
    let mut state = 0x1234_5678_9abc_def0_u64;
    (0..size)
        .map(|i| match shape {
            "constant" => 0,
            "uniform" => i as u8,
            "skewed" => u8::from(i % 100 == 0),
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

fn table(pairs: &[(u8, usize)]) -> Distribution {
    let mut counts = [0usize; 256];
    for &(b, c) in pairs {
        counts[b as usize] = c;
    }
    Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap())
}

fn benchmarks(c: &mut Criterion) {
    // Count the bytes, then score byte 0: counting dominates large inputs.
    let mut group = c.benchmark_group("surprisal_bytes");
    group.sampling_mode(SamplingMode::Flat);
    for shape in ["constant", "uniform", "skewed", "mixed"] {
        for size in [
            16, 64, 256, 1024, 4096, 16384, 65536, 1048576, 10485760, 104857600,
        ] {
            let data = input(size, shape);
            group.throughput(Throughput::Bytes(size as u64));
            group.bench_function(BenchmarkId::new(shape, size), |b| {
                b.iter(|| {
                    let d = Distribution::from_bytes(black_box(&data));
                    black_box(surprisal(black_box(0), &d).unwrap())
                })
            });
        }
    }
    group.finish();

    let mut group = c.benchmark_group("surprisal_reuse");
    let mixed = Distribution::from_bytes(&input(65536, "mixed"));
    let skewed = Distribution::from_bytes(&input(65536, "skewed"));
    let constant = Distribution::from_bytes(&input(65536, "constant"));
    let extreme = table(&[(0, (1 << 60) - 1), (1, 1)]);
    for (name, d, symbol) in [
        ("minority", &skewed, 1u8),
        ("majority", &skewed, 0),
        ("absent", &skewed, 2),
        ("certain", &constant, 0),
        ("extreme_majority", &extreme, 0),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| black_box(surprisal(black_box(symbol), black_box(d)).unwrap()))
        });
    }
    group.bench_function("all_bytes", |b| {
        b.iter(|| {
            let d = black_box(&mixed);
            (0..=255u8).fold(0.0, |sum, symbol| sum + surprisal(symbol, d).unwrap())
        })
    });
    group.finish();

    let mut group = c.benchmark_group("self_information");
    for (name, p) in [
        ("one", 1.0),
        ("half", 0.5),
        ("tenth", 0.1),
        ("near_one", 1.0f64.next_down()),
        ("subnormal", 5e-324),
        ("zero", 0.0),
    ] {
        group.bench_function(name, |b| {
            b.iter(|| black_box(self_information(black_box(p)).unwrap()))
        });
    }
    group.finish();

    let mut group = c.benchmark_group("surprisal_edges");
    let empty = Distribution::from_bytes(b"");
    group.bench_function("empty", |b| {
        b.iter(|| black_box(surprisal(black_box(0), black_box(&empty)).unwrap_err()))
    });
    group.bench_function("invalid_probability", |b| {
        b.iter(|| black_box(self_information(black_box(f64::NAN)).unwrap_err()))
    });
    group.finish();
}

criterion_group! {name=benches;config=Criterion::default().sample_size(10).warm_up_time(Duration::from_millis(100)).measurement_time(Duration::from_millis(500));targets=benchmarks}
criterion_main!(benches);
