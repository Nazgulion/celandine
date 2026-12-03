//! Isolated, single-threaded allocation check; the Rust test harness is disabled.

use celandine::complexity::{lz76_complexity, subword_complexity, subword_complexity_profile};
use celandine::distribution::{ByteHistogram, Distribution};
use celandine::distribution::{NgramDistribution, ngram_counts, ngram_probabilities};
use celandine::divergence::{
    jensen_shannon_distance, jensen_shannon_distance_distribution, jensen_shannon_divergence,
    jensen_shannon_divergence_distribution, total_variation_distance,
    total_variation_distance_distribution,
};
use celandine::entropy::{
    collision_entropy, collision_entropy_distribution, hartley_entropy,
    hartley_entropy_distribution, min_entropy, min_entropy_distribution, renyi_entropy,
    renyi_entropy_distribution, shannon, shannon_distribution, shannon_distribution_with_base,
    shannon_with_base, tsallis_entropy, tsallis_entropy_distribution,
};
use celandine::transforms::ngrams;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAllocator;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: Every operation forwards the caller's original allocation contract to
// System. Counting uses only atomics and never allocates or alters the pointers.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: Forwarded unchanged from GlobalAlloc's caller.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: Forwarded unchanged from GlobalAlloc's caller.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: Forwarded unchanged from GlobalAlloc's caller.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Forwarded unchanged from GlobalAlloc's caller.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn main() {
    use celandine::information::{
        pointwise_mutual_information, pointwise_mutual_information_distribution,
    };
    // Reuse derives both marginals on the stack; empty and mismatched byte
    // calls return before building a joint table.
    let large_x: Vec<u8> = (0..1024 * 1024).map(|i| (i % 251) as u8).collect();
    let large_y: Vec<u8> = (0..1024 * 1024).map(|i| (i % 241) as u8).collect();
    let all_bytes: Vec<u8> = (0..=255).collect();
    for (x, y, pair) in [
        (b"".as_slice(), b"".as_slice(), (0, 0)),
        (b"AABB", b"XXYY", (b'A', b'X')),
        (b"AABB", b"XXYY", (b'A', b'Y')),
        (b"AABB", b"XXYY", (b'Z', b'X')),
        (b"AABB", b"XYXY", (b'B', b'Y')),
        (&all_bytes, &all_bytes, (7, 7)),
        (&large_x, &large_y, (3, 3)),
        (&large_x, &large_y, (3, 250)),
    ] {
        let d = celandine::distribution::joint_probabilities(x, y).unwrap();
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        for _ in 0..3 {
            let _ = black_box(pointwise_mutual_information_distribution(
                black_box(&d),
                black_box(pair),
            ));
        }
        assert_eq!(
            ALLOCATIONS.load(Ordering::Relaxed),
            before,
            "pointwise reuse allocated"
        );
    }
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    for (x, y) in [
        (b"".as_slice(), b"".as_slice()),
        (b"AB", b"X"),
        (b"", b"X"),
        (&large_x, &large_y[1..]),
    ] {
        assert!(
            black_box(pointwise_mutual_information(
                black_box(x),
                black_box(y),
                (0, 0)
            ))
            .is_err()
        );
    }
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed),
        before,
        "pointwise empty/error allocated"
    );
    use celandine::divergence::{hellinger_distance, hellinger_distance_distribution};
    let large_hellinger: Vec<u8> = (0..1024 * 1024).map(|i| (i % 251) as u8).collect();
    let all_bytes: Vec<u8> = (0..=255).collect();
    for (p, q) in [
        (b"".as_slice(), b"".as_slice()),
        (b"AB", b""),
        (b"", b"AB"),
        (b"AAAB", b"AB"),
        (b"AAA", b"BB"),
        (b"AAAB", b"AAAAAABB"),
        (&all_bytes[..128], &all_bytes),
        (&large_hellinger, &large_hellinger[1..]),
    ] {
        let (pd, qd) = (Distribution::from_bytes(p), Distribution::from_bytes(q));
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let byte = black_box(hellinger_distance(black_box(p), black_box(q)));
        let reuse = black_box(hellinger_distance_distribution(
            black_box(&pd),
            black_box(&qd),
        ));
        let swapped = black_box(hellinger_distance_distribution(
            black_box(&qd),
            black_box(&pd),
        ));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before, "hellinger");
        assert_eq!(byte, reuse);
        assert_eq!(reuse, swapped);
    }
    use celandine::divergence::{kl_divergence, kl_divergence_distribution};
    let large_kl: Vec<u8> = (0..1024 * 1024).map(|i| (i % 251) as u8).collect();
    for (p, q) in [
        (b"".as_slice(), b"".as_slice()),
        (b"AB", b""),
        (b"", b"AB"),
        (b"AAAB", b"AB"),
        (b"AB", b"A"),
        (b"AAAB", b"AAAAAABB"),
        (&large_kl, &large_kl[1..]),
        (&large_kl[1..], &large_kl),
    ] {
        let (pd, qd) = (Distribution::from_bytes(p), Distribution::from_bytes(q));
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let byte = black_box(kl_divergence(black_box(p), black_box(q)));
        let reuse = black_box(kl_divergence_distribution(black_box(&pd), black_box(&qd)));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before, "kl");
        assert_eq!(byte, reuse);
    }
    use celandine::information::{self_information, surprisal};
    let large_surprisal = vec![7u8; 1024 * 1024];
    for data in [b"".as_slice(), b"A", b"AAAB", &large_surprisal] {
        let d = Distribution::from_bytes(data);
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        for symbol in 0..=255u8 {
            let _ = black_box(surprisal(black_box(symbol), black_box(&d)));
        }
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before, "surprisal");
    }
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    for p in [
        0.0,
        -0.0,
        0.25,
        1.0,
        5e-324,
        f64::NAN,
        -1.0,
        1.5,
        f64::INFINITY,
    ] {
        let _ = black_box(self_information(black_box(p)));
    }
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed),
        before,
        "self_information"
    );
    use celandine::entropy::{conditional_entropy, conditional_entropy_distribution};
    for (x, y) in [
        (b"".as_slice(), b"".as_slice()),
        (b"ABCD", b"XXYY"),
        (b"AAAABC", b"XXXXYY"),
    ] {
        let d = celandine::distribution::joint_probabilities(x, y).unwrap();
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        black_box(conditional_entropy_distribution(black_box(&d)));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
    }
    for (x, y) in [
        (b"".as_slice(), b"".as_slice()),
        (b"", b"A"),
        (b"A", b""),
        (b"AB", b"X"),
    ] {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let _ = black_box(conditional_entropy(black_box(x), black_box(y)));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
    }
    use celandine::complexity::{Lz76Summary, lz76_complexity_asymptotic, lz76_phrase_density};
    let large_lz = vec![0u8; 10 * 1024 * 1024];
    for data in [b"".as_slice(), b"A", b"ABAB", b"ABC", &large_lz] {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let s = black_box(Lz76Summary::from_bytes(black_box(data)));
        black_box((
            s.len(),
            s.is_empty(),
            s.phrase_count(),
            s.support_size(),
            s.phrase_density(),
        ));
        black_box(lz76_phrase_density(black_box(data)));
        for k in [0, 1, 2, 256, 257, usize::MAX] {
            let _ = black_box(s.asymptotic(black_box(k)));
            let _ = black_box(lz76_complexity_asymptotic(black_box(data), black_box(k)));
        }
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
    }
    use celandine::distribution::{JointDistribution, joint_counts, joint_probabilities};
    use celandine::entropy::{joint_entropy, joint_entropy_distribution};
    use celandine::information::{mutual_information, mutual_information_distribution};
    for (x, y) in [(b"".as_slice(), b"".as_slice()), (b"AABB", b"XYXY")] {
        let counts = joint_counts(x, y).unwrap();
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let d = JointDistribution::from_counts(counts);
        black_box(d.counts().count(b'A', b'X'));
        black_box(d.counts().counts().map(|(_, c)| c).sum::<usize>());
        black_box(d.probability(b'A', b'X'));
        black_box(d.probabilities().map(|(_, p)| p).sum::<f64>());
        black_box(d.marginal_x());
        black_box(d.marginal_y());
        black_box(joint_entropy_distribution(&d));
        black_box(mutual_information_distribution(&d));
        assert_eq!(
            ALLOCATIONS.load(Ordering::Relaxed),
            before,
            "joint reuse allocated"
        );
    }
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    black_box(joint_counts(b"", b"")).unwrap();
    black_box(joint_probabilities(b"", b"")).unwrap();
    assert_eq!(joint_entropy(b"", b""), Ok(0.0));
    assert_eq!(mutual_information(b"", b""), Ok(0.0));
    assert!(black_box(mutual_information(b"AB", b"X")).is_err());
    assert!(black_box(joint_counts(b"AB", b"X")).is_err());
    assert!(black_box(joint_probabilities(b"", b"X")).is_err());
    assert!(black_box(joint_entropy(b"X", b"")).is_err());
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed),
        before,
        "joint empty/error allocated"
    );

    use celandine::entropy::block_entropy_profile;
    for size in [0usize, 1, 16, 64, 65536, 10 * 1024 * 1024] {
        let data: Vec<_> = (0..size).map(|i| i as u8).collect();
        for maximum in [0, 1, usize::MAX] {
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            let p = block_entropy_profile(black_box(&data), black_box(maximum));
            black_box(p.len());
            black_box(p.size_hint());
            black_box(p.clone().count());
            black_box(p.clone().last());
            black_box(p.clone().nth(usize::MAX));
            black_box(p.clone().nth_back(usize::MAX));
            black_box(p.clone().nth(size.saturating_sub(1)));
            black_box(p.clone().nth_back(size.saturating_sub(1)));
            black_box(p.take(1).sum::<f64>());
            assert_eq!(
                ALLOCATIONS.load(Ordering::Relaxed),
                before,
                "profile evaluated discarded orders"
            );
        }
    }

    use celandine::entropy::{conditional_entropy_order, conditional_entropy_order_distribution};
    for data in [b"".as_slice(), b"A", b"ABABAB", b"AAB", b"AABA"] {
        for order in [0, data.len().saturating_sub(1), data.len(), usize::MAX] {
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            black_box(conditional_entropy_order(black_box(data), black_box(order)));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
        for n in [1, 2, 3, usize::MAX] {
            let d = ngram_probabilities(data, n).unwrap();
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            black_box(conditional_entropy_order_distribution(black_box(&d)));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
    }

    use celandine::entropy::{block_entropy, block_entropy_distribution};
    for data in [b"".as_slice(), b"A", b"ABABA", b"AAAA", b"AABBA"] {
        for n in [0, 1, data.len().max(1), data.len() + 1, usize::MAX] {
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            let _ = black_box(block_entropy(black_box(data), black_box(n)));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
        for n in [1, 2, 3, usize::MAX] {
            let d = ngram_probabilities(data, n).unwrap();
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            black_box(block_entropy_distribution(black_box(&d)));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
    }

    use celandine::complexity::{
        normalized_jensen_shannon_complexity as complexity,
        normalized_jensen_shannon_complexity_distribution as reuse,
    };
    for data in [b"".as_slice(), b"AAAA", b"AAAB", b"ABCD"] {
        let d = celandine::distribution::Distribution::from_bytes(data);
        for k in [0, 1, 2, 3, 4, 256, 257, usize::MAX] {
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            let _ = black_box(complexity(black_box(data), black_box(k)));
            let _ = black_box(reuse(black_box(&d), black_box(k)));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
    }

    use celandine::transforms::blocks;
    let block_data = vec![0; 10 * 1024 * 1024];
    for size in [0, 1, 3, 8, block_data.len() + 1, usize::MAX] {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        if let Ok(iter) = blocks(black_box(&block_data), black_box(size)) {
            black_box(iter.remainder());
            black_box(iter.len());
            black_box(iter.clone().nth(usize::MAX));
            black_box(iter.clone().nth_back(usize::MAX));
            black_box(iter.clone().last());
            black_box(iter.clone().count());
            for block in iter.take(32) {
                black_box(block);
            }
        }
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
    }

    use celandine::transforms::windows;
    let window_data = vec![0; 10 * 1024 * 1024];
    for width in [0, 1, 8, window_data.len() + 1, usize::MAX] {
        for step in [0, 1, 4, usize::MAX] {
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            if let Ok(iter) = windows(black_box(&window_data), black_box(width), black_box(step)) {
                black_box(iter.len());
                black_box(iter.clone().nth(usize::MAX));
                black_box(iter.clone().nth_back(usize::MAX));
                black_box(iter.clone().last());
                black_box(iter.clone().count());
                for block in iter.take(32) {
                    black_box(block);
                }
            }
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
        }
    }

    use celandine::compression::{
        CompressionDistanceComponents as Parts, Compressor, compression_distance_components,
        normalized_compression_distance,
    };
    struct Literal;
    impl Compressor for Literal {
        type Error = std::convert::Infallible;
        fn compressed_len(&self, data: &[u8]) -> Result<usize, Self::Error> {
            Ok(data.len() + 1)
        }
    }
    for (x, y, allocations) in [
        (b"".as_slice(), b"".as_slice(), 0),
        (b"", b"A", 0),
        (b"A", b"", 0),
        (b"AB", b"CD", 1),
    ] {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        black_box(normalized_compression_distance(black_box(x), black_box(y), &Literal).unwrap());
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed) - before, allocations);
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        black_box(compression_distance_components(black_box(x), black_box(y), &Literal).unwrap());
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed) - before, allocations);
    }
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    for parts in [
        Parts { x: 0, y: 0, xy: 0 },
        Parts { x: 3, y: 3, xy: 5 },
        Parts {
            x: usize::MAX,
            y: usize::MAX,
            xy: usize::MAX - 1,
        },
    ] {
        let _ = black_box(black_box(parts).normalized_distance());
    }
    assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);

    // Regression: skipping must not evaluate discarded block lengths. A Map
    // adapter ran the counting closure on skipped entries on Rust 1.90.
    let data = b"ABCDEFGHIJKLMNOP";
    let before = ALLOCATIONS.load(Ordering::Relaxed);
    assert_eq!(
        subword_complexity_profile(black_box(data)).nth(data.len()),
        Some(1)
    );
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed) - before,
        0,
        "profile nth skipping allocated"
    );
    assert_eq!(
        subword_complexity_profile(black_box(data)).nth_back(data.len()),
        Some(1)
    );
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed) - before,
        0,
        "profile nth_back skipping allocated"
    );
    assert_eq!(
        subword_complexity_profile(black_box(data)).nth(usize::MAX),
        None
    );
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed) - before,
        0,
        "exhausted profile skipping allocated"
    );
    // Regression: the default count/last consumed every entry, building a
    // count table for each length n=2..L-1 (O(L^3 log L) for full profiles).
    // Only the final length-L entry may be evaluated, and it needs no table.
    assert_eq!(
        subword_complexity_profile(black_box(data)).count(),
        data.len() + 1
    );
    assert_eq!(subword_complexity_profile(black_box(data)).last(), Some(1));
    assert_eq!(
        ALLOCATIONS.load(Ordering::Relaxed) - before,
        0,
        "profile count/last evaluated discarded lengths"
    );
    for size in [
        0, 1, 16, 64, 256, 1024, 4096, 16384, 65536, 1048576, 10485760,
    ] {
        let data: Vec<u8> = (0..size).map(|i| i as u8).collect();
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        black_box(lz76_complexity(black_box(&data))); // Cycling input, including 10 MiB.
        for n in [0, 1, size, size + 1, usize::MAX] {
            black_box(subword_complexity(black_box(&data), black_box(n)));
        }
        let profile = subword_complexity_profile(black_box(&data));
        black_box(profile.len());
        let _ = black_box(profile.clone());
        black_box(profile.clone().take(2).sum::<usize>());
        black_box(profile.clone().nth(size));
        black_box(profile.clone().nth_back(size));
        black_box(profile.clone().nth(usize::MAX));
        black_box(profile.rev().take(1).sum::<usize>());
        for n in [1, 2, 8, size.max(1), usize::MAX] {
            for block in ngrams(black_box(&data), black_box(n)).unwrap() {
                black_box(block);
            }
        }
        assert!(ngrams(black_box(&data), 0).is_err());
        assert!(ngram_counts(black_box(&data), 0).is_err());
        assert!(ngram_probabilities(black_box(&data), 0).is_err());
        black_box(ngram_counts(black_box(&data), usize::MAX).unwrap());
        black_box(ngram_probabilities(black_box(&data), usize::MAX).unwrap());
        let histogram = ByteHistogram::from_bytes(black_box(&data));
        black_box(histogram.support_size());
        let reconstructed = ByteHistogram::try_from_counts(*histogram.counts()).unwrap();
        let d = Distribution::from_counts(reconstructed);
        let other = Distribution::from_bytes(b"AAAB");
        assert_eq!(
            black_box(total_variation_distance(
                black_box(&data),
                black_box(b"AAAB")
            ))
            .is_ok(),
            size > 0
        );
        assert_eq!(
            black_box(total_variation_distance_distribution(
                black_box(&d),
                black_box(&other)
            ))
            .is_ok(),
            size > 0
        );
        assert!(total_variation_distance(black_box(&data), black_box(b"")).is_err());
        assert!(total_variation_distance_distribution(&d, &Distribution::from_bytes(b"")).is_err());
        assert_eq!(
            black_box(jensen_shannon_divergence(
                black_box(&data),
                black_box(b"AAAB")
            ))
            .is_ok(),
            size > 0
        );
        assert_eq!(
            black_box(jensen_shannon_distance(
                black_box(&data),
                black_box(b"AAAB")
            ))
            .is_ok(),
            size > 0
        );
        assert_eq!(
            black_box(jensen_shannon_divergence_distribution(
                black_box(&d),
                black_box(&other)
            ))
            .is_ok(),
            size > 0
        );
        assert_eq!(
            black_box(jensen_shannon_distance_distribution(
                black_box(&d),
                black_box(&other)
            ))
            .is_ok(),
            size > 0
        );
        let empty = Distribution::from_bytes(b"");
        assert!(jensen_shannon_divergence(black_box(&data), black_box(b"")).is_err());
        assert!(jensen_shannon_distance(black_box(&data), black_box(b"")).is_err());
        assert!(jensen_shannon_divergence_distribution(&d, &empty).is_err());
        assert!(jensen_shannon_distance_distribution(&d, &empty).is_err());
        black_box(d.probabilities().sum::<f64>());
        black_box(d.probability(255));
        black_box(shannon_distribution(black_box(&d)));
        black_box(shannon(black_box(&data)));
        for base in [1.0_f64.next_up(), 2.0, std::f64::consts::E, 10.0, f64::MAX] {
            black_box(shannon_with_base(black_box(&data), black_box(base))).unwrap();
            black_box(shannon_distribution_with_base(
                black_box(&d),
                black_box(base),
            ))
            .unwrap();
        }
        for base in [f64::NAN, f64::INFINITY, -1.0, 0.0, 0.5, 1.0] {
            assert!(black_box(shannon_with_base(black_box(&data), black_box(base))).is_err());
            assert!(
                black_box(shannon_distribution_with_base(
                    black_box(&d),
                    black_box(base)
                ))
                .is_err()
            );
        }
        black_box(hartley_entropy_distribution(black_box(&d)));
        black_box(hartley_entropy(black_box(&data)));
        black_box(collision_entropy_distribution(black_box(&d)));
        black_box(collision_entropy(black_box(&data)));
        black_box(min_entropy_distribution(black_box(&d)));
        black_box(min_entropy(black_box(&data)));
        for alpha in [
            0.0,
            0.5,
            1.0 - 1e-8,
            1.0,
            1.0 + 1e-8,
            2.0,
            f64::MAX,
            f64::INFINITY,
        ] {
            black_box(renyi_entropy_distribution(black_box(&d), black_box(alpha))).unwrap();
            black_box(renyi_entropy(black_box(&data), black_box(alpha))).unwrap();
        }
        for q in [
            0.0,
            0.1,
            0.5,
            1.0_f64.next_down(),
            1.0,
            1.0_f64.next_up(),
            2.0,
            f64::MAX,
        ] {
            black_box(tsallis_entropy_distribution(black_box(&d), black_box(q))).unwrap();
            black_box(tsallis_entropy(black_box(&data), black_box(q))).unwrap();
        }
        for q in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(black_box(tsallis_entropy(black_box(&data), black_box(q))).is_err());
            assert!(black_box(tsallis_entropy_distribution(black_box(&d), black_box(q))).is_err());
        }
        assert!(black_box(renyi_entropy(black_box(&data), f64::NAN)).is_err());
        assert!(black_box(renyi_entropy_distribution(black_box(&d), -1.0)).is_err());
        let after = ALLOCATIONS.load(Ordering::Relaxed);
        assert_eq!(after - before, 0, "allocations for {size} bytes");
    }
    // Construction may allocate; moving counts and reading the table must not.
    for data in [&b""[..], b"A", b"ABABA", b"AAAA", &[0, 255, 128, 0]] {
        for n in [1, 2, 8] {
            let counts = ngram_counts(black_box(data), n).unwrap();
            let before = ALLOCATIONS.load(Ordering::Relaxed);
            let d = NgramDistribution::from_counts(counts);
            black_box(d.ngram_len());
            black_box(d.sample_size());
            black_box(d.support_size());
            black_box(d.is_empty());
            black_box(d.counts().counts().map(|(_, c)| c).sum::<usize>());
            black_box(d.probabilities().map(|(_, p)| p).sum::<f64>());
            black_box(d.probability(black_box(b"AB")));
            assert_eq!(ALLOCATIONS.load(Ordering::Relaxed) - before, 0);
        }
    }
    for data in [&b""[..], b"A", b"AAAA", b"101101011", b"010011101101100"] {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        black_box(lz76_complexity(black_box(data)));
        assert_eq!(ALLOCATIONS.load(Ordering::Relaxed), before);
    }
    println!(
        "Allocation checks passed: existing byte metrics and n-gram extraction (0 B–10 MiB), invalid/oversized n-grams, count reuse/queries, subword fast paths/lazy skipping, and LZ76."
    );
}
