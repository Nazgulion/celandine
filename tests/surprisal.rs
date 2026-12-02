//! Self-information and surprisal: definitions, boundaries, identities and references.
use celandine::{
    distribution::{ByteHistogram, Distribution},
    entropy::{shannon, shannon_distribution},
    information::{EmptyDistribution, InvalidProbability, self_information, surprisal},
};
use proptest::{prelude::*, test_runner::RngSeed};
use std::f64::consts::LN_2;

fn close(actual: f64, expected: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= 1e-12,
        "{actual:e} vs {expected:e}"
    );
}

fn positive_zero(value: f64) -> bool {
    value.to_bits() == 0.0f64.to_bits()
}

fn table(pairs: &[(u8, usize)]) -> Distribution {
    let mut counts = [0usize; 256];
    for &(b, c) in pairs {
        counts[b as usize] = c;
    }
    Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap())
}

#[test]
fn hand_verified_probabilities() {
    // -log2(2^-k) = k exactly for every positive power of two, including subnormals.
    for k in 0..=1074 {
        let p = 2.0f64.powi(-k);
        let p = if k > 1022 {
            f64::from_bits(1u64 << (1074 - k))
        } else {
            p
        };
        assert_eq!(self_information(p), Ok(k as f64), "2^-{k}");
    }
    assert_eq!(self_information(5e-324), Ok(1074.0));
    // log2(4/3) = 2 - log2(3); log2(10) for p = 0.1 (an inexact binary value).
    close(self_information(0.75).unwrap(), 2.0 - 3.0f64.log2());
    close(self_information(0.1).unwrap(), 10.0f64.log2());
    assert!(positive_zero(self_information(1.0).unwrap()));
    assert_eq!(self_information(0.0), Ok(f64::INFINITY));
    assert_eq!(self_information(-0.0), Ok(f64::INFINITY));
    // Just below one: -log2(1-2^-53) = 2^-53/ln 2 + O(2^-106).
    let below = 1.0f64.next_down();
    let expected = 2.0f64.powi(-53) / LN_2;
    let actual = self_information(below).unwrap();
    assert!(actual > 0.0 && ((actual - expected) / expected).abs() < 1e-12);
}

#[test]
fn every_invalid_probability_class_is_rejected() {
    for p in [
        f64::NAN,
        -f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1.0,
        -5e-324,
        -f64::MIN_POSITIVE,
        1.0f64.next_up(),
        1.5,
        2.0,
        f64::MAX,
    ] {
        assert_eq!(self_information(p), Err(InvalidProbability), "{p:e}");
    }
    assert_eq!(
        InvalidProbability.to_string(),
        "probability must be finite and within [0, 1]"
    );
}

#[test]
fn hand_verified_empirical_surprisal() {
    let d = Distribution::from_bytes(b"AAAB");
    assert_eq!(surprisal(b'B', &d), Ok(2.0)); // -log2(1/4)
    close(surprisal(b'A', &d).unwrap(), 2.0 - 3.0f64.log2()); // -log2(3/4)
    assert_eq!(surprisal(b'Z', &d), Ok(f64::INFINITY)); // unobserved
    let d = Distribution::from_bytes(b"ABC");
    close(surprisal(b'A', &d).unwrap(), 3.0f64.log2());
    let d = Distribution::from_bytes(b"AAAA");
    assert!(positive_zero(surprisal(b'A', &d).unwrap()));
    let all: Vec<u8> = (0..=255).collect();
    let d = Distribution::from_bytes(&all);
    for b in 0..=255 {
        assert_eq!(surprisal(b, &d), Ok(8.0));
    }
    let empty = Distribution::from_bytes(b"");
    for b in [0, b'A', 255] {
        assert_eq!(surprisal(b, &empty), Err(EmptyDistribution));
    }
    let zero_counts = table(&[]);
    assert_eq!(surprisal(0, &zero_counts), Err(EmptyDistribution));
    assert_eq!(
        EmptyDistribution.to_string(),
        "surprisal requires a nonempty distribution"
    );
}

#[test]
fn extreme_counts_keep_tiny_positive_surprisal() {
    // c/n = 1-2^-60 rounds to 1.0 in f64, so the probability path loses everything;
    // the count path keeps -log2(1-x) = (x + x^2/2 + ...)/ln 2 with x = 2^-60.
    let d = table(&[(0, (1 << 60) - 1), (1, 1)]);
    assert_eq!(d.probability(0), 1.0);
    assert!(positive_zero(self_information(d.probability(0)).unwrap()));
    let x = 2.0f64.powi(-60);
    let expected = (x + x * x / 2.0) / LN_2;
    let actual = surprisal(0, &d).unwrap();
    assert!(
        ((actual - expected) / expected).abs() < 1e-14,
        "{actual:e} vs {expected:e}"
    );
    assert_eq!(surprisal(1, &d), Ok(60.0));
    // The largest representable total: 2^64-1 with a single rare observation.
    let d = table(&[(0, usize::MAX - 1), (255, 1)]);
    let x = 1.0 / usize::MAX as f64;
    let actual = surprisal(0, &d).unwrap();
    assert!(actual > 0.0 && ((actual - x / LN_2) / (x / LN_2)).abs() < 1e-14);
    close(surprisal(255, &d).unwrap(), 64.0);
    assert!(positive_zero(
        surprisal(0, &table(&[(0, usize::MAX)])).unwrap()
    ));
    assert_eq!(surprisal(1, &table(&[(0, usize::MAX)])), Ok(f64::INFINITY));
}

#[test]
fn one_half_boundary_is_monotone() {
    // Counts floor(n/2) and floor(n/2)+1 straddle one bit from opposite sides.
    for n in [
        2usize,
        3,
        5,
        101,
        (1 << 20) + 1,
        (1 << 53) + 1,
        (1 << 62) + 1,
        usize::MAX,
    ] {
        let half = n / 2;
        let d = table(&[(10, half), (20, n - half)]);
        let rare = surprisal(10, &d).unwrap();
        let common = surprisal(20, &d).unwrap();
        assert!(rare >= 1.0 && common <= 1.0 && rare >= common, "n={n}");
        if n % 2 == 0 {
            assert_eq!((rare, common), (1.0, 1.0));
        }
    }
}

#[test]
fn independent_high_precision_fixtures() {
    let (mut rows, mut tiny, mut counts_rows) = (0, 0, 0);
    for line in include_str!("data/surprisal.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let actual = match f[0] {
            "p" => self_information(f[1].parse().unwrap()).map_err(|_| ()),
            "c" => {
                let mut pairs = Vec::new();
                if f[1] != "-" {
                    for cell in f[1].split(',') {
                        let (b, c) = cell.split_once(':').unwrap();
                        pairs.push((b.parse().unwrap(), c.parse().unwrap()));
                    }
                }
                counts_rows += 1;
                surprisal(f[2].parse().unwrap(), &table(&pairs)).map_err(|_| ())
            }
            kind => panic!("unknown fixture kind {kind}"),
        };
        rows += 1;
        if f[3] == "error" {
            assert_eq!(actual, Err(()), "{line}");
            continue;
        }
        let actual = actual.unwrap();
        let expected: f64 = f[3].parse().unwrap();
        if expected.is_infinite() || expected == 0.0 {
            assert_eq!(actual.to_bits(), expected.to_bits(), "{line}");
            continue;
        }
        close(actual, expected);
        assert!(actual > 0.0, "{line}");
        if f[4] == "1" {
            assert!(
                ((actual - expected) / expected).abs() <= 1e-12,
                "{actual:e} vs {expected:e}"
            );
            tiny += 1;
        }
    }
    assert_eq!(rows, 3101);
    assert!(counts_rows > 1500 && tiny > 100);
}

fn counts_strategy() -> impl Strategy<Value = [usize; 256]> {
    // Sparse tables with counts from 1 up to 2^56, so 256 of them never overflow.
    prop::collection::vec((any::<u8>(), 1usize..(1 << 56)), 1..40).prop_map(|cells| {
        let mut counts = [0usize; 256];
        for (b, c) in cells {
            counts[b as usize] = c;
        }
        counts
    })
}

proptest! {
    #![proptest_config(ProptestConfig{cases:256,rng_seed:RngSeed::Fixed(20261202),..ProptestConfig::default()})]

    #[test]
    fn shannon_is_mean_surprisal(data in prop::collection::vec(0u8..32, 1..600)) {
        let d = Distribution::from_bytes(&data);
        let mean: f64 = (0..=255u8)
            .filter(|&b| d.histogram().count(b) > 0)
            .map(|b| d.probability(b) * surprisal(b, &d).unwrap())
            .sum();
        close(mean, shannon_distribution(&d));
        close(mean, shannon(&data));
    }

    #[test]
    fn counts_agree_with_probability_path(counts in counts_strategy(), b in any::<u8>()) {
        let d = Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap());
        let value = surprisal(b, &d).unwrap();
        let reference = self_information(d.probability(b)).unwrap();
        if counts[b as usize] == 0 {
            prop_assert_eq!(value, f64::INFINITY);
            prop_assert_eq!(reference, f64::INFINITY);
        } else {
            prop_assert!((value - reference).abs() <= 1e-12 * value.max(1.0));
            prop_assert!(value >= 0.0 && value.is_sign_positive());
        }
    }

    #[test]
    fn dyadic_probabilities_are_exact(k in 1u32..64) {
        // c/n = 2^-k with n = 2^k: both paths return exactly k bits.
        let n = 1usize << k;
        let d = table(&[(1, 1), (2, n - 1)]);
        prop_assert_eq!(surprisal(1, &d), Ok(f64::from(k)));
        prop_assert_eq!(self_information(d.probability(1)), Ok(f64::from(k)));
        let d = table(&[(1, n / 2), (2, n / 2)]);
        prop_assert_eq!(surprisal(1, &d), Ok(1.0));
    }

    #[test]
    fn rarer_bytes_are_never_less_surprising(counts in counts_strategy()) {
        let d = Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap());
        let mut order: Vec<u8> = (0..=255).collect();
        order.sort_by_key(|&b| counts[b as usize]);
        let values: Vec<f64> = order.iter().map(|&b| surprisal(b, &d).unwrap()).collect();
        for (i, pair) in values.windows(2).enumerate() {
            prop_assert!(pair[0] >= pair[1], "{} before {}", order[i], order[i + 1]);
        }
    }

    #[test]
    fn self_information_is_monotone(a in 0.0f64..=1.0, b in 0.0f64..=1.0) {
        let (low, high) = if a <= b { (a, b) } else { (b, a) };
        prop_assert!(self_information(low).unwrap() >= self_information(high).unwrap());
    }

    #[test]
    fn independent_events_add(m in 1u64..(1 << 26), n in 1u64..(1 << 26), e in 26i32..500, f in 26i32..500) {
        // Mantissas below 2^26 make the product exact; exponents keep it normal.
        let p = m as f64 * 2.0f64.powi(-e);
        let q = n as f64 * 2.0f64.powi(-f);
        prop_assume!(p <= 1.0 && q <= 1.0);
        let joint = self_information(p * q).unwrap();
        let sum = self_information(p).unwrap() + self_information(q).unwrap();
        prop_assert!((joint - sum).abs() <= 1e-12 * sum.max(1.0), "{joint:e} vs {sum:e}");
        // Powers of two are exact in every term.
        let (p2, q2) = (2.0f64.powi(-e), 2.0f64.powi(-f));
        prop_assert_eq!(self_information(p2 * q2).unwrap(), f64::from(e + f));
    }

    #[test]
    fn range_and_domain(bits in prop_oneof![any::<u64>(), 0u64..=0x3ff0_0000_0000_0000]) {
        // The second strategy samples every bit pattern in [+0, 1] uniformly.
        let p = f64::from_bits(bits);
        match self_information(p) {
            Ok(value) => {
                prop_assert!((0.0..=1.0).contains(&p));
                prop_assert!(!value.is_nan() && value.is_sign_positive());
                prop_assert_eq!(value.is_infinite(), p == 0.0);
                prop_assert_eq!(value == 0.0, p == 1.0);
            }
            Err(InvalidProbability) => prop_assert!(p.is_nan() || !(0.0..=1.0).contains(&p)),
        }
    }

    #[test]
    fn certainty_is_positive_zero(count in 1usize..=usize::MAX, b in any::<u8>()) {
        let d = table(&[(b, count)]);
        prop_assert!(positive_zero(surprisal(b, &d).unwrap()));
        prop_assert_eq!(surprisal(b.wrapping_add(1), &d), Ok(f64::INFINITY));
    }
}
