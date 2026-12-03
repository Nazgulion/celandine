//! Isolated development memory probe; run with scripts/measure_memory.py.
//! Reports requested peak heap bytes separately from process RSS collected by GNU time.

#[path = "support/joint_input.rs"]
mod joint_input;
#[path = "support/peak_allocator.rs"]
mod peak_allocator;

use celandine::complexity::{lz76_complexity, subword_complexity, subword_complexity_profile};
use celandine::distribution::{ByteHistogram, Distribution, ngram_counts, ngram_probabilities};
use celandine::divergence::{
    hellinger_distance, hellinger_distance_distribution, jensen_shannon_distance,
    jensen_shannon_distance_distribution, jensen_shannon_divergence,
    jensen_shannon_divergence_distribution, kl_divergence, kl_divergence_distribution,
    total_variation_distance, total_variation_distance_distribution,
};
use celandine::entropy::*;
use celandine::information::{
    mutual_information, mutual_information_distribution, pointwise_mutual_information,
    pointwise_mutual_information_distribution, self_information, surprisal,
};
use celandine::transforms::ngrams;
use std::hint::black_box;

#[global_allocator]
static ALLOCATOR: peak_allocator::PeakAllocator = peak_allocator::PeakAllocator;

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

fn entropy(data: &[u8]) -> usize {
    let h = ByteHistogram::from_bytes(black_box(data));
    let d = Distribution::from_counts(ByteHistogram::try_from_counts(*h.counts()).unwrap());
    black_box(shannon(black_box(data)));
    black_box(hartley_entropy(black_box(data)));
    black_box(collision_entropy(black_box(data)));
    black_box(min_entropy(black_box(data)));
    black_box(shannon_distribution(black_box(&d)));
    black_box(hartley_entropy_distribution(black_box(&d)));
    black_box(collision_entropy_distribution(black_box(&d)));
    black_box(min_entropy_distribution(black_box(&d)));
    for order in [
        0.0,
        0.5,
        1.0_f64.next_down(),
        1.0,
        1.0_f64.next_up(),
        2.0,
        f64::MAX,
    ] {
        black_box(renyi_entropy(black_box(data), black_box(order))).unwrap();
        black_box(tsallis_entropy(black_box(data), black_box(order))).unwrap();
        black_box(renyi_entropy_distribution(black_box(&d), black_box(order))).unwrap();
        black_box(tsallis_entropy_distribution(
            black_box(&d),
            black_box(order),
        ))
        .unwrap();
    }
    for base in [1.0_f64.next_up(), 2.0, std::f64::consts::E, 10.0, f64::MAX] {
        black_box(shannon_with_base(black_box(data), black_box(base))).unwrap();
        black_box(shannon_distribution_with_base(
            black_box(&d),
            black_box(base),
        ))
        .unwrap();
    }
    d.support_size()
}

// Scores every byte from exact counts and through its rounded probability.
fn surprisal_all(d: &Distribution) {
    for symbol in 0..=255u8 {
        let _ = black_box(surprisal(black_box(symbol), black_box(d)));
        let _ = black_box(self_information(black_box(d.probability(symbol))));
    }
}

// The first aligned pair is observed in every nonempty sample; empty samples
// query (0, 0) and take the EmptyDistribution path.
fn first_pair(x: &[u8], y: &[u8]) -> (u8, u8) {
    (
        x.first().copied().unwrap_or(0),
        y.first().copied().unwrap_or(0),
    )
}

fn run_joint(operation: &str, x: &[u8], y: &[u8]) -> (usize, usize, usize) {
    use celandine::distribution::{joint_counts, joint_probabilities};
    use celandine::entropy::{conditional_entropy, conditional_entropy_distribution};
    if matches!(
        operation,
        "joint_reuse"
            | "joint_marginals"
            | "mutual_reuse"
            | "conditional_pair_reuse"
            | "pointwise_reuse"
    ) {
        let d = joint_probabilities(x, y).unwrap();
        return peak_allocator::measure(|| {
            if operation == "pointwise_reuse" {
                let _ = black_box(pointwise_mutual_information_distribution(
                    black_box(&d),
                    black_box(first_pair(x, y)),
                ));
            } else if operation == "conditional_pair_reuse" {
                black_box(conditional_entropy_distribution(black_box(&d)));
            } else if operation == "mutual_reuse" {
                black_box(mutual_information_distribution(black_box(&d)));
            } else if operation == "joint_reuse" {
                black_box(joint_entropy_distribution(black_box(&d)));
            } else {
                black_box(black_box(&d).marginal_x());
                black_box(black_box(&d).marginal_y());
            }
            d.support_size()
        });
    }
    peak_allocator::measure(|| match operation {
        "joint_input" | "mutual_input" | "conditional_pair_input" | "pointwise_input" => 0,
        "pointwise" => {
            let _ = black_box(pointwise_mutual_information(
                black_box(x),
                black_box(y),
                black_box(first_pair(x, y)),
            ));
            0
        }
        "conditional_pair" => {
            black_box(conditional_entropy(black_box(x), black_box(y)).unwrap());
            0
        }
        "mutual" => {
            black_box(mutual_information(black_box(x), black_box(y)).unwrap());
            0
        }
        "joint_counts" => {
            black_box(joint_counts(black_box(x), black_box(y)).unwrap()).support_size()
        }
        "joint_entropy" => {
            black_box(joint_entropy(black_box(x), black_box(y)).unwrap());
            0
        }
        _ => unreachable!(),
    })
}

fn run(operation: &str, data: &[u8], n: usize) -> (usize, usize, usize) {
    use celandine::complexity::{Lz76Summary, lz76_complexity_asymptotic, lz76_phrase_density};
    if operation == "lz76_normalized_reuse" {
        let summary = Lz76Summary::from_bytes(data);
        return peak_allocator::measure(|| {
            let s = black_box(&summary);
            black_box((s.phrase_density(), s.asymptotic(black_box(256)).unwrap()));
            s.support_size()
        });
    }
    if matches!(
        operation,
        "block_profile" | "block_profile_metadata" | "block_profile_select"
    ) {
        return peak_allocator::measure(|| {
            let p = block_entropy_profile(black_box(data), black_box(n));
            let len = p.len();
            match operation {
                "block_profile" => {
                    black_box(p.sum::<f64>());
                }
                "block_profile_metadata" => {
                    black_box(p.size_hint());
                    black_box(p.clone().count());
                }
                _ => {
                    black_box(p.clone().last());
                    black_box(p.clone().nth(len.saturating_sub(1)));
                    black_box(p.clone().nth_back(len.saturating_sub(1)));
                }
            }
            len
        });
    }

    if operation == "conditional_order" {
        return peak_allocator::measure(|| {
            // n records the joint block length; the context order is n-1.
            black_box(conditional_entropy_order(black_box(data), black_box(n - 1)));
            0 // Unreported support: avoid another counting pass.
        });
    }
    if operation == "conditional_order_reuse" {
        let d = ngram_probabilities(data, n).unwrap();
        return peak_allocator::measure(|| {
            black_box(conditional_entropy_order_distribution(black_box(&d)));
            d.support_size()
        });
    }

    if operation == "block_entropy" {
        return peak_allocator::measure(|| {
            black_box(block_entropy(black_box(data), black_box(n)).unwrap());
            // The byte API exposes no support count. Do not recount in the probe.
            0
        });
    }
    if operation == "block_entropy_reuse" {
        let d = ngram_probabilities(data, n).unwrap();
        return peak_allocator::measure(|| {
            black_box(block_entropy_distribution(black_box(&d)));
            d.support_size()
        });
    }

    if matches!(operation, "total_variation" | "jensen_shannon") {
        // Two overlapping views share the one resident input allocation.
        let other = &data[data.len().min(1)..];
        let p = Distribution::from_bytes(data);
        let q = Distribution::from_bytes(other);
        return peak_allocator::measure(|| {
            if operation == "jensen_shannon" {
                let _ = black_box(jensen_shannon_divergence(black_box(data), black_box(other)));
                let _ = black_box(jensen_shannon_distance(black_box(data), black_box(other)));
                let _ = black_box(jensen_shannon_divergence_distribution(
                    black_box(&p),
                    black_box(&q),
                ));
                let _ = black_box(jensen_shannon_distance_distribution(
                    black_box(&p),
                    black_box(&q),
                ));
            } else {
                let _ = black_box(total_variation_distance(black_box(data), black_box(other)));
                let _ = black_box(total_variation_distance_distribution(
                    black_box(&p),
                    black_box(&q),
                ));
            }
            p.support_size()
        });
    }
    if matches!(operation, "hellinger" | "hellinger_reuse") {
        // Overlapping views of one resident input: P = data and Q = data[1..],
        // compared in both argument orders.
        let other = &data[data.len().min(1)..];
        let p = Distribution::from_bytes(data);
        let q = Distribution::from_bytes(other);
        return peak_allocator::measure(|| {
            if operation == "hellinger" {
                let _ = black_box(hellinger_distance(black_box(data), black_box(other)));
                let _ = black_box(hellinger_distance(black_box(other), black_box(data)));
            } else {
                let _ = black_box(hellinger_distance_distribution(
                    black_box(&p),
                    black_box(&q),
                ));
                let _ = black_box(hellinger_distance_distribution(
                    black_box(&q),
                    black_box(&p),
                ));
            }
            p.support_size()
        });
    }
    if matches!(operation, "kl" | "kl_reuse") {
        // Overlapping views of one resident input; P = data and Q = data[1..] in
        // both directions, so one direction may be infinite at small sizes.
        let other = &data[data.len().min(1)..];
        let p = Distribution::from_bytes(data);
        let q = Distribution::from_bytes(other);
        return peak_allocator::measure(|| {
            if operation == "kl" {
                let _ = black_box(kl_divergence(black_box(data), black_box(other)));
                let _ = black_box(kl_divergence(black_box(other), black_box(data)));
            } else {
                let _ = black_box(kl_divergence_distribution(black_box(&p), black_box(&q)));
                let _ = black_box(kl_divergence_distribution(black_box(&q), black_box(&p)));
            }
            p.support_size()
        });
    }
    #[cfg(feature = "compression-deflate")]
    if operation == "ncd" {
        // Equal-size reversed inputs, both prepared before operation accounting.
        let other: Vec<_> = data.iter().rev().copied().collect();
        black_box(&other);
        return peak_allocator::measure(|| {
            let parts = celandine::compression::compression_distance_components(
                black_box(data),
                black_box(&other),
                &celandine::compression::Zlib,
            )
            .unwrap();
            black_box(parts.normalized_distance().unwrap());
            parts.xy
        });
    }
    if operation == "ncd_input" {
        let other: Vec<_> = data.iter().rev().copied().collect();
        black_box(&other);
        return peak_allocator::measure(|| {
            black_box((&other, data));
            0
        });
    }
    if operation == "reuse" {
        let d = ngram_probabilities(data, n).unwrap();
        return peak_allocator::measure(|| {
            for pair in black_box(&d).probabilities() {
                black_box(pair);
            }
            d.support_size()
        });
    }
    if operation == "surprisal_reuse" {
        let d = Distribution::from_bytes(data);
        return peak_allocator::measure(|| {
            surprisal_all(black_box(&d));
            d.support_size()
        });
    }
    #[cfg(not(feature = "compression-deflate"))]
    assert!(
        !matches!(operation, "compression" | "ncd"),
        "enable compression-deflate for this measurement"
    );
    peak_allocator::measure(|| match operation {
        "input" => {
            black_box(data);
            0
        }
        "statistical_complexity" => {
            let d = Distribution::from_bytes(black_box(data));
            black_box(
                celandine::complexity::normalized_jensen_shannon_complexity_distribution(
                    black_box(&d),
                    black_box(256),
                )
                .unwrap(),
            );
            d.support_size()
        }
        "entropy" => entropy(data),
        "surprisal" => {
            let d = Distribution::from_bytes(black_box(data));
            surprisal_all(&d);
            d.support_size()
        }
        "lz76" => lz76_complexity(black_box(data)),
        "lz76_density" => {
            black_box(lz76_phrase_density(black_box(data)));
            0
        }
        "lz76_asymptotic" => {
            black_box(lz76_complexity_asymptotic(black_box(data), black_box(256)).unwrap());
            0
        }
        "lz76_summary" => black_box(Lz76Summary::from_bytes(black_box(data))).support_size(),
        #[cfg(feature = "compression-deflate")]
        "compression" => celandine::compression::compressed_length(
            black_box(data),
            &celandine::compression::Zlib,
        )
        .unwrap(),
        "subword" => subword_complexity(black_box(data), black_box(n)),
        "subword_profile" => subword_complexity_profile(black_box(data))
            .take(black_box(n))
            .fold(0usize, usize::wrapping_add),
        "blocks" => {
            let iter = celandine::transforms::blocks(black_box(data), black_box(n)).unwrap();
            black_box(iter.remainder());
            let mut count = 0;
            for block in iter {
                black_box(block);
                count += 1;
            }
            count
        }
        "windows" => {
            let mut count = 0;
            for block in
                celandine::transforms::windows(black_box(data), black_box(8), black_box(n)).unwrap()
            {
                black_box(block);
                count += 1;
            }
            count
        }
        "extract" => {
            for block in ngrams(black_box(data), black_box(n)).unwrap() {
                black_box(block);
            }
            0
        }
        "counts" => {
            let counts = ngram_counts(black_box(data), black_box(n)).unwrap();
            black_box(&counts);
            counts.support_size()
        }
        "probabilities" => {
            let d = ngram_probabilities(black_box(data), black_box(n)).unwrap();
            black_box(&d);
            d.support_size()
        }
        _ => unreachable!(),
    })
}

fn main() {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    if args.is_empty() || args == ["--self-check"] {
        peak_allocator::self_check();
        let (support, peak, calls) = run("counts", b"ABABA", 2);
        assert_eq!(support, 2);
        assert!(peak > 0 && calls > 0);
        assert_eq!(run("extract", b"ABABA", 2).1, 0);
        assert!(run("block_entropy", b"ABABA", 2).1 > 0);
        assert_eq!(run_joint("joint_input", b"AB", b"XY"), (0, 0, 0));
        assert_eq!(run_joint("conditional_pair_input", b"AB", b"XY"), (0, 0, 0));
        assert_eq!(run_joint("conditional_pair", b"", b""), (0, 0, 0));
        assert!(run_joint("conditional_pair", b"AB", b"XX").1 > 0);
        assert_eq!(run_joint("conditional_pair_reuse", b"AB", b"XX"), (2, 0, 0));
        assert_eq!(run_joint("mutual_input", b"AB", b"XY"), (0, 0, 0));
        assert_eq!(run_joint("mutual", b"", b""), (0, 0, 0));
        assert!(run_joint("mutual", b"AB", b"XY").1 > 0);
        assert_eq!(run_joint("mutual_reuse", b"AB", b"XY"), (2, 0, 0));
        assert_eq!(run_joint("pointwise_input", b"AB", b"XY"), (0, 0, 0));
        assert_eq!(run_joint("pointwise", b"", b""), (0, 0, 0));
        assert!(run_joint("pointwise", b"AB", b"XY").1 > 0);
        assert_eq!(run_joint("pointwise_reuse", b"AB", b"XY"), (2, 0, 0));
        assert_eq!(run_joint("pointwise_reuse", b"", b""), (0, 0, 0));
        assert_eq!(run_joint("joint_counts", b"", b""), (0, 0, 0));
        assert!(run_joint("joint_counts", b"AB", b"XY").1 > 0);
        assert!(run_joint("joint_entropy", b"AB", b"XY").1 > 0);
        assert_eq!(run_joint("joint_reuse", b"AB", b"XY"), (2, 0, 0));
        assert_eq!(run_joint("joint_marginals", b"AB", b"XY"), (2, 0, 0));
        assert!(run("conditional_order", b"AABA", 2).1 > 0);
        assert!(run("block_profile", b"AABB", 4).1 > 0);
        assert_eq!(run("block_profile", b"AABB", 0), (0, 0, 0));
        assert_eq!(run("block_profile", b"AABB", 1), (1, 0, 0));
        assert_eq!(
            run("block_profile_metadata", b"AABB", usize::MAX),
            (4, 0, 0)
        );
        assert_eq!(run("block_profile_select", b"AABB", usize::MAX), (4, 0, 0));
        assert_eq!(run("conditional_order", b"AABA", 1), (0, 0, 0));
        assert_eq!(run("conditional_order", b"AABA", 4), (0, 0, 0));
        assert_eq!(run("conditional_order", b"AABA", usize::MAX), (0, 0, 0));
        assert_eq!(run("conditional_order_reuse", b"AABA", 2), (3, 0, 0));
        assert_eq!(run("block_entropy", b"ABABA", 1), (0, 0, 0));
        assert_eq!(run("block_entropy", b"ABABA", usize::MAX), (0, 0, 0));
        assert_eq!(run("block_entropy_reuse", b"ABABA", 2), (2, 0, 0));
        assert_eq!(run("statistical_complexity", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("blocks", b"ABCDEFGH", 3), (2, 0, 0));
        assert_eq!(run("windows", b"ABCDEFGHIJKLMNOP", 4), (3, 0, 0));
        assert_eq!(run("reuse", b"ABABA", 2).1, 0);
        assert_eq!(run("total_variation", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("surprisal", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("surprisal", b"", 1), (0, 0, 0));
        assert_eq!(run("surprisal_reuse", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("jensen_shannon", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("kl", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("kl", b"", 1), (0, 0, 0));
        assert_eq!(run("kl_reuse", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("hellinger", b"AAAB", 1), (2, 0, 0));
        assert_eq!(run("hellinger", b"", 1), (0, 0, 0));
        assert_eq!(run("hellinger_reuse", b"AAAB", 1), (2, 0, 0));
        for op in [
            "lz76_density",
            "lz76_asymptotic",
            "lz76_summary",
            "lz76_normalized_reuse",
        ] {
            assert_eq!(run(op, b"", 1), (0, 0, 0));
            let (_, peak, calls) = run(op, b"ABAB", 1);
            assert_eq!((peak, calls), (0, 0));
        }
        assert_eq!(run("lz76", b"", 1), (0, 0, 0));
        assert_eq!(run("lz76", b"A", 1), (1, 0, 0));
        assert_eq!(run("lz76", b"AAAA", 1), (2, 0, 0));
        assert_eq!(run("lz76", b"101101011", 1), (5, 0, 0));
        assert_eq!(run("subword", b"ABABA", 0), (1, 0, 0));
        assert_eq!(run("subword", b"ABABA", 1), (2, 0, 0));
        assert_eq!(run("subword", b"ABABA", 5), (1, 0, 0));
        assert_eq!(run("subword", b"ABABA", usize::MAX), (0, 0, 0));
        let (count, peak, calls) = run("subword", b"ABABA", 2);
        assert_eq!(count, 2);
        assert!(peak > 0 && calls > 0);
        assert_eq!(run("subword_profile", b"ABABA", 2), (3, 0, 0));
        let (sum, peak, calls) = run("subword_profile", b"ABABA", 6);
        assert_eq!(sum, 10);
        assert!(peak > 0 && calls > 0);
        #[cfg(feature = "compression-deflate")]
        {
            let (length, peak, calls) = run("compression", b"A", 1);
            assert_eq!(length, 9);
            assert!(peak > 0 && calls > 0);
        }
        println!(
            "Peak-memory probe self-check passed (allocate, zero, grow, shrink, free, reset, n-grams)."
        );
        return;
    }
    assert_eq!(
        args.len(),
        4,
        "expected: operation shape input_bytes ngram_length"
    );
    let operation = &args[0];
    let shape = &args[1];
    assert!(matches!(
        operation.as_str(),
        "mutual"
            | "mutual_input"
            | "mutual_reuse"
            | "conditional_pair"
            | "conditional_pair_input"
            | "conditional_pair_reuse"
            | "pointwise"
            | "pointwise_input"
            | "pointwise_reuse"
            | "joint_input"
            | "joint_counts"
            | "joint_entropy"
            | "joint_reuse"
            | "joint_marginals"
            | "input"
            | "entropy"
            | "extract"
            | "counts"
            | "probabilities"
            | "reuse"
            | "total_variation"
            | "jensen_shannon"
            | "kl"
            | "kl_reuse"
            | "hellinger"
            | "hellinger_reuse"
            | "surprisal"
            | "surprisal_reuse"
            | "subword"
            | "subword_profile"
            | "lz76"
            | "lz76_density"
            | "lz76_asymptotic"
            | "lz76_summary"
            | "lz76_normalized_reuse"
            | "compression"
            | "ncd"
            | "ncd_input"
            | "windows"
            | "blocks"
            | "statistical_complexity"
            | "block_entropy"
            | "block_entropy_reuse"
            | "conditional_order"
            | "conditional_order_reuse"
            | "block_profile"
            | "block_profile_metadata"
            | "block_profile_select"
    ));
    assert!(matches!(
        shape.as_str(),
        "constant" | "uniform" | "skewed" | "mixed"
    ));
    let size: usize = args[2].parse().unwrap();
    let n: usize = args[3].parse().unwrap();
    assert!(size <= 100 * 1024 * 1024);
    assert!(
        n > 0
            || matches!(
                operation.as_str(),
                "input"
                    | "subword"
                    | "subword_profile"
                    | "block_profile"
                    | "block_profile_metadata"
                    | "block_profile_select"
            )
    );
    if operation.starts_with("joint_")
        || matches!(
            operation.as_str(),
            "mutual"
                | "mutual_input"
                | "mutual_reuse"
                | "conditional_pair"
                | "conditional_pair_input"
                | "conditional_pair_reuse"
                | "pointwise"
                | "pointwise_input"
                | "pointwise_reuse"
        )
    {
        let (mut x, mut y) = joint_input::input(size, shape);
        for data in [&mut x, &mut y] {
            for byte in data.iter_mut().step_by(4096) {
                *byte = black_box(*byte);
            }
        }
        let checksum = x
            .iter()
            .chain(&y)
            .fold(0u64, |sum, &b| sum.wrapping_add(u64::from(b)));
        black_box(checksum);
        let (support, peak, calls) = run_joint(operation, black_box(&x), black_box(&y));
        println!("{operation},{shape},{size},{n},{support},{peak},{calls},{checksum}");
        return;
    }
    let mut data = input(size, shape);
    // Force writes to each 4 KiB page even for zero-filled buffers, then read all
    // bytes. Input RSS must not be hidden by lazily mapped shared zero pages.
    for byte in data.iter_mut().step_by(4096) {
        *byte = black_box(*byte);
    }
    let checksum = data
        .iter()
        .fold(0u64, |sum, &byte| sum.wrapping_add(u64::from(byte)));
    black_box(checksum);
    let (support, peak, calls) = run(operation, black_box(&data), n);
    println!("{operation},{shape},{size},{n},{support},{peak},{calls},{checksum}");
}
