//! Kullback–Leibler divergence D(P||Q): direction, infinities, zeros, identities and references.
//!
//! Throughout, the FIRST argument is the reference law P and the SECOND is the
//! comparison law Q. Expected values come from the definition, never from the API.
use celandine::{
    distribution::{ByteHistogram, Distribution},
    divergence::{
        EmptyDistribution, jensen_shannon_divergence_distribution, kl_divergence,
        kl_divergence_distribution, total_variation_distance_distribution,
    },
    entropy::shannon,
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

fn kl(p: &Distribution, q: &Distribution) -> f64 {
    kl_divergence_distribution(p, q).unwrap()
}

fn pairwise(values: &[f64]) -> f64 {
    match values.len() {
        0 => 0.0,
        1 => values[0],
        n => pairwise(&values[..n / 2]) + pairwise(&values[n / 2..]),
    }
}

fn probabilities(data: &[u8]) -> [f64; 256] {
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    counts.map(|c| c as f64 / data.len() as f64)
}

#[test]
fn hand_verified_values_and_direction() {
    // P = AAAB = (3/4, 1/4) is the reference law; Q = AB = (1/2, 1/2).
    // D(P||Q) = 3/4*log2(3/2) + 1/4*log2(1/2) = (3/4)*log2(3) - 1.
    let forward = kl_divergence(b"AAAB", b"AB").unwrap();
    close(forward, 0.75 * 3.0f64.log2() - 1.0);
    // D(Q||P) = 1/2*log2(2/3) + 1/2*log2(2) = 1 - (1/2)*log2(3): a different number.
    let backward = kl_divergence(b"AB", b"AAAB").unwrap();
    close(backward, 1.0 - 0.5 * 3.0f64.log2());
    assert!((forward - backward).abs() > 0.018, "asymmetry");
    // Cross-entropy of P under Q's code is exactly 1 bit; D is the excess over H(P).
    close(forward, 1.0 - shannon(b"AAAB"));
    // A = (1) against AB = (1/2, 1/2): 1*log2(1/(1/2)) = 1 bit; reversed, Q misses B.
    close(kl_divergence(b"A", b"AB").unwrap(), 1.0);
    assert_eq!(kl_divergence(b"AB", b"A"), Ok(f64::INFINITY));
    // Bytes absent from P contribute nothing even when Q gives them mass.
    close(kl_divergence(b"A", b"ABCD").unwrap(), 2.0);
    let expected = 2.0 / 3.0 * (16.0f64 / 3.0).log2() + 1.0 / 3.0 * (8.0f64 / 3.0).log2();
    close(kl_divergence(b"AAB", b"ABCCCCCC").unwrap(), expected);
    // A point mass against the uniform byte law costs log2(256) = 8 bits.
    let all: Vec<u8> = (0..=255).collect();
    close(kl_divergence(b"Z", &all).unwrap(), 8.0);
    assert_eq!(kl_divergence(&all, b"Z"), Ok(f64::INFINITY));
    // Sample sizes may differ: (1/6, 2/6, 3/6) against 7 equally likely bytes.
    let q = b"ABCDEFG".repeat(5);
    let expected: f64 = [1.0f64, 2.0, 3.0]
        .iter()
        .map(|c| c / 6.0 * (c / 6.0 * 7.0).log2())
        .sum();
    close(kl_divergence(b"ABBCCC", &q).unwrap(), expected);
}

#[test]
fn equal_and_proportional_laws_give_positive_zero() {
    for (p, q) in [
        (&b"AB"[..], &b"BA"[..]),
        (b"AAAB", b"AAAAAABB"),
        (b"AAAAAABB", b"AAAB"),
        (b"Z", b"ZZZZZZZ"),
    ] {
        assert!(positive_zero(kl_divergence(p, q).unwrap()), "{p:?} {q:?}");
    }
    let third = usize::MAX / 3;
    assert_eq!(3 * third, usize::MAX);
    let big = table(&[(0, third), (1, 2 * third)]);
    let small = table(&[(0, 1), (1, 2)]);
    assert!(positive_zero(kl(&big, &small)));
    assert!(positive_zero(kl(&small, &big)));
    let uniform = law(&[usize::MAX / 256; 256]);
    assert!(positive_zero(kl(&uniform, &law(&[1; 256]))));
}

#[test]
fn infinity_when_q_misses_an_observed_byte() {
    // Every other byte matches exactly, yet one unmatched observation is infinite.
    assert_eq!(
        kl(&table(&[(0, 5), (1, 5), (2, 1)]), &table(&[(0, 5), (1, 5)])),
        f64::INFINITY
    );
    assert_eq!(kl_divergence(b"AAA", b"BB"), Ok(f64::INFINITY));
    // A single rare observation among 2^64-1: TV is about 5.4e-20, D is still infinite.
    let p = table(&[(0, usize::MAX - 1), (255, 1)]);
    let q = table(&[(0, usize::MAX)]);
    assert!(total_variation_distance_distribution(&p, &q).unwrap() < 1e-19);
    assert_eq!(kl(&p, &q), f64::INFINITY);
    // The other direction only has p=0 at byte 255, which contributes nothing.
    let x = 1.0 / usize::MAX as f64;
    let reverse = kl(&q, &p);
    assert!(reverse > 0.0 && ((reverse - x / LN_2) / (x / LN_2)).abs() < 1e-12);
    // The infinity is found wherever the missing byte sits, including the last label.
    let mut left = [1usize; 256];
    let mut right = [1usize; 256];
    right[255] = 0;
    assert_eq!(kl(&law(&left), &law(&right)), f64::INFINITY);
    left[255] = 0;
    assert!(positive_zero(kl(&law(&left), &law(&right))));
}

#[test]
fn empty_inputs_are_errors_before_infinity() {
    for (p, q) in [
        (&b""[..], &b""[..]),
        (b"", b"AB"),
        (b"AB", b""),
        (b"ABC", b""), // would be infinite, but emptiness is reported first
    ] {
        assert_eq!(kl_divergence(p, q), Err(EmptyDistribution));
        let (p, q) = (Distribution::from_bytes(p), Distribution::from_bytes(q));
        assert_eq!(kl_divergence_distribution(&p, &q), Err(EmptyDistribution));
    }
    let zero = law(&[0; 256]);
    assert_eq!(
        kl_divergence_distribution(&table(&[(1, 3)]), &zero),
        Err(EmptyDistribution)
    );
    assert_eq!(
        EmptyDistribution.to_string(),
        "comparison requires two nonempty distributions"
    );
}

#[test]
fn tiny_divergences_survive_rounded_probabilities() {
    // P = (k+1, k-1)/2k against Q = (1/2, 1/2), k = 2^62. Both probabilities of P
    // round to exactly 0.5, so a probability-based sum would return zero. With
    // e = 1/k, D = [(1+e)ln(1+e) + (1-e)ln(1-e)]/(2 ln 2) = (e^2/2 + e^4/12 + ...)/ln 2.
    let k = 1usize << 62;
    let p = table(&[(0, k + 1), (1, k - 1)]);
    let q = table(&[(0, k), (1, k)]);
    assert_eq!((p.probability(0), p.probability(1)), (0.5, 0.5));
    let e = 1.0 / k as f64;
    let expected = e * e / 2.0 / LN_2;
    for actual in [kl(&p, &q), kl(&q, &p)] {
        // D(Q||P) = -ln(1-e^2)/(2 ln 2) has the same leading term.
        assert!(
            actual > 0.0 && ((actual - expected) / expected).abs() < 1e-14,
            "{actual:e} vs {expected:e}"
        );
    }
    // Different sample sizes for the same comparison law change nothing.
    assert_eq!(kl(&p, &table(&[(0, 3), (1, 3)])), kl(&p, &q));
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
    let (mut checked, mut skipped, mut tiny, mut infinite, mut zero) = (0, 0, 0, 0, 0);
    for line in include_str!("data/kl.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        let (Some(p), Some(q)) = (parse(f[1]), parse(f[2])) else {
            skipped += 1; // Totals too wide for this target's usize.
            continue;
        };
        let actual = kl_divergence_distribution(&law(&p), &law(&q));
        let (n, m) = (p.iter().sum::<usize>(), q.iter().sum::<usize>());
        if n <= 4096 && m <= 4096 {
            assert_eq!(kl_divergence(&bytes(&p), &bytes(&q)), actual, "{}", f[0]);
        }
        checked += 1;
        if f[3] == "error" {
            assert_eq!(actual, Err(EmptyDistribution), "{}", f[0]);
            continue;
        }
        let actual = actual.unwrap();
        let expected: f64 = f[3].parse().unwrap();
        if expected.is_infinite() || expected == 0.0 {
            assert_eq!(actual.to_bits(), expected.to_bits(), "{}", f[0]);
            infinite += usize::from(expected.is_infinite());
            zero += usize::from(expected == 0.0);
            continue;
        }
        assert!(actual > 0.0, "{}", f[0]);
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
    assert_eq!(checked + skipped, 1263);
    assert!(checked >= 1200 && tiny > 150 && infinite > 300 && zero > 200);
}

fn sample() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(0u8..12, 1..400)
}

fn counts(data: &[u8]) -> [usize; 256] {
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    counts
}

proptest! {
    #![proptest_config(ProptestConfig{cases:256,rng_seed:RngSeed::Fixed(20261203),..ProptestConfig::default()})]

    #[test]
    fn gibbs_nonnegativity_and_zero_iff_equal(p in sample(), q in sample(), repeats in 1usize..6) {
        let d = kl_divergence(&p, &q).unwrap();
        prop_assert!(d >= 0.0 && d.is_sign_positive());
        let (a, b) = (counts(&p), counts(&q));
        let equal = (0..256).all(|i| a[i] * q.len() == b[i] * p.len());
        prop_assert_eq!(d == 0.0, equal);
        prop_assert!(positive_zero(kl_divergence(&p, &p).unwrap()));
        prop_assert!(positive_zero(kl_divergence(&p.repeat(repeats), &p).unwrap()));
    }

    #[test]
    fn infinite_exactly_when_q_misses_a_byte_of_p(p in sample(), q in sample()) {
        let d = kl_divergence(&p, &q).unwrap();
        let (a, b) = (counts(&p), counts(&q));
        prop_assert_eq!(d.is_infinite(), (0..256).any(|i| a[i] > 0 && b[i] == 0));
        prop_assert!(!d.is_nan());
    }

    #[test]
    fn equals_cross_entropy_minus_entropy(p in sample(), q in sample()) {
        // Independent f64 evaluation of H(P,Q) - H(P) = -sum p log2 q + sum p log2 p.
        let (a, b) = (probabilities(&p), probabilities(&q));
        prop_assume!((0..256).all(|i| a[i] == 0.0 || b[i] > 0.0));
        let cross = pairwise(&(0..256).filter(|&i| a[i] > 0.0).map(|i| -a[i] * b[i].log2()).collect::<Vec<_>>());
        let entropy = pairwise(&(0..256).filter(|&i| a[i] > 0.0).map(|i| -a[i] * a[i].log2()).collect::<Vec<_>>());
        close(kl_divergence(&p, &q).unwrap(), cross - entropy);
        close(entropy, shannon(&p));
    }

    #[test]
    fn invariant_under_scaling_either_count_table(p in sample(), q in sample(), k in 1usize..(1 << 30)) {
        let (a, b) = (counts(&p), counts(&q));
        let d = kl(&law(&a), &law(&b));
        for (left, right) in [(a.map(|c| c * k), b), (a, b.map(|c| c * k))] {
            let scaled = kl(&law(&left), &law(&right));
            if d.is_infinite() || d == 0.0 {
                prop_assert_eq!(scaled.to_bits(), d.to_bits());
            } else {
                prop_assert!(((scaled - d) / d).abs() <= 1e-12, "{scaled:e} vs {d:e}");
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
        let d = kl_divergence(&p, &q).unwrap();
        let renamed = kl_divergence(&rename(&p), &rename(&q)).unwrap();
        if d.is_infinite() || d == 0.0 {
            prop_assert_eq!(renamed.to_bits(), d.to_bits());
        } else {
            prop_assert!(((renamed - d) / d).abs() <= 1e-12, "{renamed:e} vs {d:e}");
        }
        // Reordering bytes within a sample changes neither law.
        let mut reversed = p.clone();
        reversed.reverse();
        prop_assert_eq!(kl_divergence(&reversed, &q), Ok(d));
    }

    #[test]
    fn byte_and_reuse_forms_agree_bit_for_bit(
        p in prop::collection::vec(any::<u8>(), 0..400),
        q in prop::collection::vec(any::<u8>(), 0..400),
    ) {
        let reuse = kl_divergence_distribution(&Distribution::from_bytes(&p), &Distribution::from_bytes(&q));
        prop_assert_eq!(kl_divergence(&p, &q).map(f64::to_bits), reuse.map(f64::to_bits));
        prop_assert_eq!(reuse.is_err(), p.is_empty() || q.is_empty());
    }

    #[test]
    fn pinsker_and_jensen_shannon_links(p in sample(), q in sample()) {
        let (a, b) = (counts(&p), counts(&q));
        let (pd, qd) = (law(&a), law(&b));
        // Pinsker in bits: TV <= sqrt(D ln 2 / 2), with the half-L1 TV convention.
        let tv = total_variation_distance_distribution(&pd, &qd).unwrap();
        let d = kl(&pd, &qd);
        prop_assert!(tv <= (d * LN_2 / 2.0).sqrt() + 1e-12, "tv={tv:e}, d={d:e}");
        // J(P,Q) = D(P||M)/2 + D(Q||M)/2, with M = (P+Q)/2 from exact counts
        // a_i*|Q| + b_i*|P| over 2|P||Q|. Q misses nothing of M's support from P or Q.
        let (n, m) = (p.len(), q.len());
        let mixture = law(&std::array::from_fn(|i| a[i] * m + b[i] * n));
        let via_kl = (kl(&pd, &mixture) + kl(&qd, &mixture)) / 2.0;
        close(via_kl, jensen_shannon_divergence_distribution(&pd, &qd).unwrap());
    }

    #[test]
    fn wide_count_tables(pairs in prop::collection::vec((any::<usize>(), any::<usize>()), 2..257), drop in any::<u8>()) {
        let mut a = [0usize; 256];
        let mut b = [0usize; 256];
        for (i, &(x, y)) in pairs.iter().enumerate() {
            (a[i], b[i]) = (x / 512 + 1, y / 512 + 1);
        }
        b[drop as usize % pairs.len()] = 0; // Q misses one observed byte of P.
        let (pd, qd) = (law(&a), law(&b));
        prop_assert_eq!(kl(&pd, &qd), f64::INFINITY);
        let d = kl(&qd, &pd);
        prop_assert!(d.is_finite() && d >= 0.0);
        let tv = total_variation_distance_distribution(&pd, &qd).unwrap();
        prop_assert!(tv <= (d * LN_2 / 2.0).sqrt() * (1.0 + 1e-12));
        let (n, m) = (pd.sample_size() as u128, qd.sample_size() as u128);
        let equal = (0..256).all(|i| b[i] as u128 * n == a[i] as u128 * m);
        prop_assert_eq!(d == 0.0, equal);
    }
}
