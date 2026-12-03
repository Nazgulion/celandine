//! Hellinger distance: conventions, metric laws, bounds and independent references.
//!
//! H(P,Q) = sqrt(sum_i (sqrt(p_i) - sqrt(q_i))^2 / 2), in [0, 1]. Expected values
//! come from the definition or the Bhattacharyya form H^2 = 1 - BC, never from
//! the API under test.
use celandine::{
    distribution::{ByteHistogram, Distribution},
    divergence::{
        EmptyDistribution, hellinger_distance, hellinger_distance_distribution,
        kl_divergence_distribution, total_variation_distance_distribution,
    },
};
use proptest::{prelude::*, test_runner::RngSeed};
use std::f64::consts::{FRAC_1_SQRT_2, LN_2, PI, SQRT_2};

fn close(actual: f64, expected: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= 1e-12,
        "{actual:e} vs {expected:e}"
    );
}

fn positive_zero(value: f64) -> bool {
    value.to_bits() == 0.0f64.to_bits()
}

fn law(counts: &[usize; 256]) -> Distribution {
    Distribution::from_counts(ByteHistogram::try_from_counts(*counts).unwrap())
}

fn table(pairs: &[(u8, usize)]) -> Distribution {
    let mut counts = [0usize; 256];
    for &(b, c) in pairs {
        counts[b as usize] = c;
    }
    law(&counts)
}

fn h(p: &Distribution, q: &Distribution) -> f64 {
    hellinger_distance_distribution(p, q).unwrap()
}

fn counts(data: &[u8]) -> [usize; 256] {
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    counts
}

// Bhattacharyya coefficient from rounded probabilities: an independent f64 oracle.
fn bhattacharyya(p: &[u8], q: &[u8]) -> f64 {
    let (a, b) = (counts(p), counts(q));
    (0..256)
        .map(|i| (a[i] as f64 / p.len() as f64 * b[i] as f64 / q.len() as f64).sqrt())
        .sum()
}

#[test]
fn hand_verified_values() {
    // AAAB = (3/4, 1/4) against AB = (1/2, 1/2): BC = sqrt(3/8) + sqrt(1/8)
    // = (sqrt 6 + sqrt 2)/4 = cos(pi/12), so H = sqrt(1 - cos(15 degrees)).
    let worked = hellinger_distance(b"AAAB", b"AB").unwrap();
    close(worked, (1.0 - (PI / 12.0).cos()).sqrt());
    let direct = ((0.75f64.sqrt() - FRAC_1_SQRT_2).powi(2) + (0.5 - FRAC_1_SQRT_2).powi(2)) / 2.0;
    close(worked, direct.sqrt());
    // A against AB: BC = sqrt(1/2), H = sqrt(1 - 1/sqrt 2).
    close(
        hellinger_distance(b"A", b"AB").unwrap(),
        (1.0 - FRAC_1_SQRT_2).sqrt(),
    );
    // Nested supports: A against ABCD has BC = sqrt(1/4) = 1/2, so H = sqrt(1/2).
    close(hellinger_distance(b"A", b"ABCD").unwrap(), FRAC_1_SQRT_2);
    // A point against the uniform byte law: BC = sqrt(1/256) = 1/16, H = sqrt(15)/4.
    let all: Vec<u8> = (0..=255).collect();
    close(hellinger_distance(b"Z", &all).unwrap(), 15f64.sqrt() / 4.0);
    // Uniform on 128 bytes against uniform on 256: BC = 128*sqrt(1/128 * 1/256) = 1/sqrt 2.
    close(
        hellinger_distance(&all[..128], &all).unwrap(),
        (1.0 - FRAC_1_SQRT_2).sqrt(),
    );
    // (1/4, 3/4) against (9/16, 7/16): BC = 3/8 + sqrt(21)/8.
    let expected = (1.0 - (3.0 + 21f64.sqrt()) / 8.0).sqrt();
    close(
        hellinger_distance(
            b"ABBB",
            &b"A"
                .repeat(9)
                .iter()
                .chain(&b"B".repeat(7))
                .copied()
                .collect::<Vec<_>>(),
        )
        .unwrap(),
        expected,
    );
    // Sample sizes may differ: (1/6, 2/6, 3/6) against 7 equally likely bytes.
    let q = b"ABCDEFG".repeat(5);
    let bc: f64 = [1.0f64, 2.0, 3.0]
        .iter()
        .map(|c| (c / 6.0 / 7.0).sqrt())
        .sum();
    close(
        hellinger_distance(b"ABBCCC", &q).unwrap(),
        (1.0 - bc).sqrt(),
    );
}

#[test]
fn symmetric_bit_for_bit() {
    for (p, q) in [
        (&b"AAAB"[..], &b"AB"[..]),
        (b"A", b"ABCD"),
        (b"ABBCCC", b"ABCDEFGABCDEFG"),
        (b"\x00\xff\xff", b"\x00\x00\x01"),
    ] {
        let forward = hellinger_distance(p, q).unwrap();
        assert_eq!(
            forward.to_bits(),
            hellinger_distance(q, p).unwrap().to_bits()
        );
    }
}

#[test]
fn equal_and_proportional_laws_give_positive_zero() {
    for (p, q) in [
        (&b"AB"[..], &b"BA"[..]),
        (b"AAAB", b"AAAAAABB"),
        (b"Z", b"ZZZZZZZ"),
    ] {
        assert!(
            positive_zero(hellinger_distance(p, q).unwrap()),
            "{p:?} {q:?}"
        );
        assert!(
            positive_zero(hellinger_distance(q, p).unwrap()),
            "{q:?} {p:?}"
        );
    }
    let third = usize::MAX / 3;
    assert_eq!(3 * third, usize::MAX);
    let big = table(&[(0, third), (1, 2 * third)]);
    let small = table(&[(0, 1), (1, 2)]);
    assert!(positive_zero(h(&big, &small)));
    assert!(positive_zero(h(&small, &big)));
    let uniform = law(&[usize::MAX / 256; 256]);
    assert!(positive_zero(h(&uniform, &law(&[1; 256]))));
}

#[test]
fn disjoint_supports_give_exactly_one() {
    assert_eq!(hellinger_distance(b"AAA", b"BB"), Ok(1.0));
    assert_eq!(hellinger_distance(b"A", b"B"), Ok(1.0));
    let all: Vec<u8> = (0..=255).collect();
    assert_eq!(hellinger_distance(&all[..128], &all[128..]), Ok(1.0));
    let n = usize::MAX;
    assert_eq!(h(&table(&[(0, n)]), &table(&[(255, n)])), 1.0);
    assert_eq!(h(&table(&[(0, n - 1), (1, 1)]), &table(&[(2, 3)])), 1.0);
    // One shared observation keeps the true value strictly below one; at 2^30
    // it is visible: H^2 = 1 - BC with BC = 1/(2^30 + 1).
    let k = 1usize << 30;
    let shared = h(&table(&[(0, k), (1, 1)]), &table(&[(1, 1), (2, k)]));
    close(shared, (1.0 - 1.0 / (k + 1) as f64).sqrt());
    assert!(shared < 1.0);
}

#[test]
fn nearly_disjoint_laws_never_exceed_one() {
    // Regression: the only shared byte has probability near 1e-17 in each law,
    // so BC = sqrt(p_2*q_2) is about 4e-17 and H = sqrt(1 - BC) = 1 - 2e-17.
    // Summing the difference form alone rounded to 1.0000000000000002 for some
    // of these tables; the range is [0, 1] exactly.
    let cases: [[(usize, usize); 3]; 4] = [
        [
            (35_529_509_497_446_834, 0),
            (0, 15_818_809_734_569_453),
            (1, 1),
        ],
        // The retained fuzz regression and its copy with the first table scaled by 3.
        [
            (35_528_409_985_819_058, 0),
            (0, 15_818_809_734_569_453),
            (1, 1),
        ],
        [
            (3 * 35_528_409_985_819_058, 0),
            (0, 15_818_809_734_569_453),
            (3, 1),
        ],
        [(usize::MAX - 1, 0), (1, 1), (0, usize::MAX - 1)],
    ];
    for pairs in cases {
        let (mut a, mut b) = ([0usize; 256], [0usize; 256]);
        for (i, &(x, y)) in pairs.iter().enumerate() {
            (a[i], b[i]) = (x, y);
        }
        let shared: f64 = (0..256)
            .map(|i| {
                (a[i] as f64 / a.iter().sum::<usize>() as f64 * b[i] as f64
                    / b.iter().sum::<usize>() as f64)
                    .sqrt()
            })
            .sum();
        assert!(shared > 0.0 && shared < 1e-15);
        let value = h(&law(&a), &law(&b));
        assert!((1.0 - 1e-15..=1.0).contains(&value), "{value:?}");
        assert_eq!(value.to_bits(), h(&law(&b), &law(&a)).to_bits());
    }
}

#[test]
fn empty_inputs_are_errors() {
    for (p, q) in [(&b""[..], &b""[..]), (b"", b"AB"), (b"AB", b"")] {
        assert_eq!(hellinger_distance(p, q), Err(EmptyDistribution));
        let (p, q) = (Distribution::from_bytes(p), Distribution::from_bytes(q));
        assert_eq!(
            hellinger_distance_distribution(&p, &q),
            Err(EmptyDistribution)
        );
    }
    assert_eq!(
        hellinger_distance_distribution(&table(&[(1, 3)]), &law(&[0; 256])),
        Err(EmptyDistribution)
    );
}

#[test]
fn tiny_distances_survive_rounded_probabilities() {
    // P = (k+1, k-1)/2k against Q = (1/2, 1/2), k = 2^62. Both probabilities of P
    // round to exactly 0.5, and sqrt(p) - sqrt(q) would cancel to zero. Exactly,
    // p_i - q_i = +-1/(2k) and sqrt(p_i) + sqrt(q_i) = sqrt 2 + O(1/k), so each
    // term is 1/(8k^2), the sum 1/(4k^2), and H = 1/(2 sqrt(2) k) + O(1/k^3).
    let k = 1usize << 62;
    let p = table(&[(0, k + 1), (1, k - 1)]);
    let q = table(&[(0, k), (1, k)]);
    assert_eq!((p.probability(0), p.probability(1)), (0.5, 0.5));
    let expected = 1.0 / (2.0 * SQRT_2 * k as f64);
    for actual in [h(&p, &q), h(&q, &p)] {
        assert!(
            actual > 0.0 && ((actual - expected) / expected).abs() < 1e-15,
            "{actual:e} vs {expected:e}"
        );
    }
    // Different sample sizes for the same comparison law change nothing here.
    assert_eq!(h(&p, &table(&[(0, 3), (1, 3)])), h(&p, &q));
    // Swapped two-point laws attain the upper TV bound: TV = sqrt(1 - BC^2).
    let n = usize::MAX;
    let (x, y) = (
        table(&[(0, n / 2), (1, n / 2 + 1)]),
        table(&[(0, n / 2 + 1), (1, n / 2)]),
    );
    let (value, tv) = (
        h(&x, &y),
        total_variation_distance_distribution(&x, &y).unwrap(),
    );
    let upper = SQRT_2 * value * (1.0 - value * value / 2.0).sqrt();
    assert!(((upper - tv) / tv).abs() < 1e-14, "{upper:e} vs {tv:e}");
}

#[test]
fn independent_high_precision_fixtures() {
    let parse = |cell: &str| -> Option<[usize; 256]> {
        let mut counts = [0usize; 256];
        let mut total = 0u128;
        if cell != "-" {
            for pair in cell.split(',') {
                let (b, c) = pair.split_once(':').unwrap();
                let c: u128 = c.parse().unwrap();
                total += c;
                counts[b.parse::<usize>().unwrap()] = usize::try_from(c).ok()?;
            }
        }
        (total <= usize::MAX as u128).then_some(counts)
    };
    let bytes = |counts: &[usize; 256]| -> Vec<u8> {
        counts
            .iter()
            .enumerate()
            .flat_map(|(b, &c)| std::iter::repeat_n(b as u8, c))
            .collect()
    };
    let (mut checked, mut skipped, mut tiny, mut one, mut zero) = (0, 0, 0, 0, 0);
    for line in include_str!("data/hellinger.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let (Some(p), Some(q)) = (parse(f[1]), parse(f[2])) else {
            skipped += 1; // Totals too wide for this target's usize.
            continue;
        };
        let actual = hellinger_distance_distribution(&law(&p), &law(&q));
        let swapped = hellinger_distance_distribution(&law(&q), &law(&p));
        assert_eq!(
            actual.map(f64::to_bits),
            swapped.map(f64::to_bits),
            "{}",
            f[0]
        );
        let (n, m) = (p.iter().sum::<usize>(), q.iter().sum::<usize>());
        if n <= 4096 && m <= 4096 {
            let byte = hellinger_distance(&bytes(&p), &bytes(&q));
            assert_eq!(byte.map(f64::to_bits), actual.map(f64::to_bits), "{}", f[0]);
        }
        checked += 1;
        if f[3] == "error" {
            assert_eq!(actual, Err(EmptyDistribution), "{}", f[0]);
            continue;
        }
        let actual = actual.unwrap();
        // "0" and "1" are exact (equal laws, disjoint supports); near-one values
        // with shared mass are written with more digits.
        if f[3] == "0" || f[3] == "1" {
            let expected: f64 = f[3].parse().unwrap();
            assert_eq!(actual.to_bits(), expected.to_bits(), "{}", f[0]);
            zero += usize::from(expected == 0.0);
            one += usize::from(expected == 1.0);
            continue;
        }
        let expected: f64 = f[3].parse().unwrap();
        assert!(actual > 0.0 && actual <= 1.0, "{}", f[0]);
        close(actual, expected);
        if f[4] == "1" {
            assert!(
                ((actual - expected) / expected).abs() <= 1e-12,
                "{}: {actual:e} vs {expected:e}",
                f[0]
            );
            tiny += 1;
        }
    }
    assert_eq!(checked + skipped, 1302);
    assert!(checked >= 1200 && tiny > 140 && one > 150 && zero > 200);
}

fn sample() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(0u8..12, 1..400)
}

proptest! {
    #![proptest_config(ProptestConfig{cases:256,rng_seed:RngSeed::Fixed(20261203),..ProptestConfig::default()})]

    #[test]
    fn symmetric_bounded_and_zero_or_one_exactly(p in sample(), q in sample()) {
        let value = hellinger_distance(&p, &q).unwrap();
        prop_assert_eq!(value.to_bits(), hellinger_distance(&q, &p).unwrap().to_bits());
        prop_assert!(value.is_sign_positive() && value <= 1.0);
        let (a, b) = (counts(&p), counts(&q));
        let equal = (0..256).all(|i| a[i] * q.len() == b[i] * p.len());
        prop_assert_eq!(value == 0.0, equal);
        let disjoint = (0..256).all(|i| a[i] == 0 || b[i] == 0);
        prop_assert_eq!(value == 1.0, disjoint);
    }

    #[test]
    fn identity_of_indiscernibles(p in sample(), repeats in 1usize..6) {
        prop_assert!(positive_zero(hellinger_distance(&p, &p).unwrap()));
        prop_assert!(positive_zero(hellinger_distance(&p.repeat(repeats), &p).unwrap()));
        let mut reversed = p.clone();
        reversed.reverse();
        prop_assert!(positive_zero(hellinger_distance(&reversed, &p).unwrap()));
    }

    #[test]
    fn triangle_inequality(x in sample(), y in sample(), z in sample()) {
        let xz = hellinger_distance(&x, &z).unwrap();
        let xy = hellinger_distance(&x, &y).unwrap();
        let yz = hellinger_distance(&y, &z).unwrap();
        prop_assert!(xz <= xy + yz + 1e-15, "{xz:e} > {xy:e} + {yz:e}");
    }

    #[test]
    fn squared_distance_is_one_minus_bhattacharyya(p in sample(), q in sample()) {
        let value = hellinger_distance(&p, &q).unwrap();
        close(value * value, 1.0 - bhattacharyya(&p, &q));
    }

    #[test]
    fn total_variation_sandwich(p in sample(), q in sample()) {
        // H^2 <= TV <= sqrt(2) H sqrt(1 - H^2/2) = sqrt(1 - BC^2), half-L1 TV.
        let (pd, qd) = (Distribution::from_bytes(&p), Distribution::from_bytes(&q));
        let value = h(&pd, &qd);
        let tv = total_variation_distance_distribution(&pd, &qd).unwrap();
        prop_assert!(value * value <= tv * (1.0 + 1e-12), "H^2={:e}, tv={tv:e}", value * value);
        let upper = SQRT_2 * value * (1.0 - value * value / 2.0).max(0.0).sqrt();
        prop_assert!(tv <= upper * (1.0 + 1e-12) + 1e-15, "tv={tv:e}, upper={upper:e}");
        // The looser form quoted by Gibbs and Su: H^2 <= TV <= sqrt(2) H.
        prop_assert!(tv <= SQRT_2 * value * (1.0 + 1e-12));
    }

    #[test]
    fn kullback_leibler_lower_bound(p in sample(), q in sample()) {
        // D(P||Q) in nats >= -2 ln BC = -2 ln(1 - H^2) >= 2 H^2.
        let (pd, qd) = (Distribution::from_bytes(&p), Distribution::from_bytes(&q));
        let value = h(&pd, &qd);
        let nats = kl_divergence_distribution(&pd, &qd).unwrap() * LN_2;
        let bound = -2.0 * (-(value * value)).ln_1p();
        prop_assert!(nats >= bound * (1.0 - 1e-12) - 1e-15, "D={nats:e}, bound={bound:e}");
        prop_assert!(bound >= 2.0 * value * value);
    }

    #[test]
    fn invariant_under_scaling_either_count_table(p in sample(), q in sample(), k in 1usize..(1 << 30)) {
        let (a, b) = (counts(&p), counts(&q));
        let value = h(&law(&a), &law(&b));
        for (left, right) in [(a.map(|c| c * k), b), (a, b.map(|c| c * k))] {
            let scaled = h(&law(&left), &law(&right));
            if value == 0.0 || value == 1.0 {
                prop_assert_eq!(scaled.to_bits(), value.to_bits());
            } else {
                prop_assert!(((scaled - value) / value).abs() <= 1e-14, "{scaled:e} vs {value:e}");
            }
        }
    }

    #[test]
    fn invariant_under_a_shared_byte_permutation(
        p in prop::collection::vec(any::<u8>(), 1..400),
        q in prop::collection::vec(any::<u8>(), 1..400),
        permutation in Just((0..=255u8).collect::<Vec<_>>()).prop_shuffle(),
    ) {
        let rename = |x: &[u8]| x.iter().map(|&b| permutation[b as usize]).collect::<Vec<_>>();
        let value = hellinger_distance(&p, &q).unwrap();
        let renamed = hellinger_distance(&rename(&p), &rename(&q)).unwrap();
        if value == 0.0 || value == 1.0 {
            prop_assert_eq!(renamed.to_bits(), value.to_bits());
        } else {
            // Summation order follows byte labels, so only rounding may change.
            prop_assert!(((renamed - value) / value).abs() <= 1e-14, "{renamed:e} vs {value:e}");
        }
        let mut reversed = p.clone();
        reversed.reverse();
        prop_assert_eq!(hellinger_distance(&reversed, &q), Ok(value));
    }

    #[test]
    fn byte_and_reuse_forms_agree_bit_for_bit(
        p in prop::collection::vec(any::<u8>(), 0..400),
        q in prop::collection::vec(any::<u8>(), 0..400),
    ) {
        let reuse = hellinger_distance_distribution(&Distribution::from_bytes(&p), &Distribution::from_bytes(&q));
        prop_assert_eq!(hellinger_distance(&p, &q).map(f64::to_bits), reuse.map(f64::to_bits));
        prop_assert_eq!(reuse.is_err(), p.is_empty() || q.is_empty());
    }

    #[test]
    fn wide_count_tables(
        pairs in prop::collection::vec((any::<usize>(), any::<usize>()), 1..257),
        shift in 0u32..64,
    ) {
        let mut a = [0usize; 256];
        let mut b = [0usize; 256];
        for (i, &(x, y)) in pairs.iter().enumerate() {
            (a[i], b[i]) = ((x >> shift) / 512, (y >> shift) / 512);
        }
        let (n, m) = (a.iter().sum::<usize>(), b.iter().sum::<usize>());
        let (pd, qd) = (law(&a), law(&b));
        let value = hellinger_distance_distribution(&pd, &qd);
        prop_assert_eq!(value.map(f64::to_bits), hellinger_distance_distribution(&qd, &pd).map(f64::to_bits));
        if n == 0 || m == 0 {
            prop_assert_eq!(value, Err(EmptyDistribution));
            return Ok(());
        }
        let value = value.unwrap();
        prop_assert!(value.is_sign_positive() && value <= 1.0);
        let equal = (0..256).all(|i| a[i] as u128 * m as u128 == b[i] as u128 * n as u128);
        prop_assert_eq!(value == 0.0, equal);
        if (0..256).all(|i| a[i] == 0 || b[i] == 0) {
            prop_assert_eq!(value, 1.0);
        }
        let tv = total_variation_distance_distribution(&pd, &qd).unwrap();
        prop_assert!(value * value <= tv * (1.0 + 1e-12), "H^2={:e}, tv={tv:e}", value * value);
        prop_assert!(tv <= SQRT_2 * value * (1.0 + 1e-12));
    }
}
