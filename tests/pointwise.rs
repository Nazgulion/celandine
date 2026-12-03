//! Pointwise mutual information: definitions, errors, identities and references.
use celandine::{
    distribution::{LengthMismatch, joint_probabilities},
    information::{
        PointwiseMutualInformationError as Error, mutual_information,
        pointwise_mutual_information as pmi, pointwise_mutual_information_distribution as reuse,
    },
};
use proptest::{prelude::*, test_runner::RngSeed};
use std::error::Error as _;

fn close(actual: f64, expected: f64) {
    assert!(
        actual.is_finite() && (actual - expected).abs() <= 1e-12 * expected.abs().max(1.0),
        "{actual:e} vs {expected:e}"
    );
}

// Exact counts from the slices, independently of the library's joint table.
fn counts(x: &[u8], y: &[u8], (a, b): (u8, u8)) -> (u128, u128, u128, u128) {
    let n = x.len() as u128;
    let cx = x.iter().filter(|&&v| v == a).count() as u128;
    let cy = y.iter().filter(|&&v| v == b).count() as u128;
    let c = x.iter().zip(y).filter(|&(&u, &v)| (u, v) == (a, b)).count() as u128;
    (c, n, cx, cy)
}

#[test]
fn worked_and_boundary_cases() {
    let third = (4.0_f64 / 3.0).log2();
    for (x, y, pair, expected) in [
        // p(A,X) = 1/2, p_x(A) = p_y(X) = 1/2: ratio 2.
        (
            b"AABB".as_slice(),
            b"XXYY".as_slice(),
            (b'A', b'X'),
            1.0_f64,
        ),
        (b"AABB", b"XXYY", (b'B', b'Y'), 1.0),
        // Each of four pairs once: 1/4 = (1/2)(1/2).
        (b"AABB", b"XYXY", (b'A', b'X'), 0.0),
        (b"AABB", b"XYXY", (b'B', b'Y'), 0.0),
        // 3/4 over (3/4)(3/4) and 1/4 over (1/4)(1/4).
        (b"AAAB", b"XXXY", (b'A', b'X'), third),
        (b"AAAB", b"XXXY", (b'B', b'Y'), 2.0),
        // AX twice, AY once, BX once: (2/4)/((3/4)(3/4)) = 8/9.
        (b"AAAB", b"XXYX", (b'A', b'X'), (8.0_f64 / 9.0).log2()),
        (b"AAAB", b"XXYX", (b'A', b'Y'), third),
        (b"ABCD", b"WXYZ", (b'C', b'Y'), 2.0),
        (b"A", b"X", (b'A', b'X'), 0.0),
        (b"AAAA", b"WXYZ", (b'A', b'Z'), 0.0),
    ] {
        let d = joint_probabilities(x, y).unwrap();
        let value = reuse(&d, pair).unwrap();
        close(value, expected);
        if expected == 0.0 {
            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
        }
        assert_eq!(value.to_bits(), pmi(x, y, pair).unwrap().to_bits());
    }
    // Both bytes occur, never together.
    for (x, y, pair) in [
        (b"AABB".as_slice(), b"XXYY".as_slice(), (b'A', b'Y')),
        (b"AAAB", b"XXXY", (b'B', b'X')),
        (b"AAAB", b"XXYX", (b'B', b'Y')),
    ] {
        assert_eq!(pmi(x, y, pair), Ok(f64::NEG_INFINITY));
    }
    // A bijective byte map: every diagonal pair has ratio 256, every other -inf.
    let all: Vec<u8> = (0..=255).collect();
    let shifted: Vec<u8> = all
        .iter()
        .map(|a| a.wrapping_mul(5).wrapping_add(3))
        .collect();
    let d = joint_probabilities(&all, &shifted).unwrap();
    for a in 0..=255u8 {
        assert_eq!(reuse(&d, (a, a.wrapping_mul(5).wrapping_add(3))), Ok(8.0));
        // 5a + 3 = a (mod 256) has no solution, so (a, a) never co-occurs.
        assert_eq!(reuse(&d, (a, a)), Ok(f64::NEG_INFINITY));
    }
    // An exact 256x256 product law: x cycles, y advances every 256 positions.
    let x: Vec<u8> = (0..65536).map(|i| i as u8).collect();
    let y: Vec<u8> = (0..65536).map(|i| (i >> 8) as u8).collect();
    let d = joint_probabilities(&x, &y).unwrap();
    for a in (0..=255u8).step_by(17) {
        for b in (0..=255u8).step_by(15) {
            assert_eq!(reuse(&d, (a, b)).unwrap().to_bits(), 0.0_f64.to_bits());
        }
    }
}

#[test]
fn errors_and_their_precedence() {
    let mismatch = |x: &[u8], y: &[u8]| {
        Err(Error::LengthMismatch(LengthMismatch {
            x_len: x.len(),
            y_len: y.len(),
        }))
    };
    // Length is checked first, before emptiness or symbol lookup.
    for (x, y, pair) in [
        (b"".as_slice(), b"X".as_slice(), (b'A', b'X')),
        (b"A", b"", (b'A', b'X')),
        (b"AB", b"X", (b'A', b'X')),
        (b"AB", b"X", (b'Z', b'Z')),
    ] {
        assert_eq!(pmi(x, y, pair), mismatch(x, y));
    }
    // Then a nonempty law, for any query.
    let empty = joint_probabilities(b"", b"").unwrap();
    for pair in [(0, 0), (b'A', b'X'), (255, 255)] {
        assert_eq!(pmi(b"", b"", pair), Err(Error::EmptyDistribution));
        assert_eq!(reuse(&empty, pair), Err(Error::EmptyDistribution));
    }
    // Then both bytes must occur in their own coordinate: 0/0 is undefined.
    let d = joint_probabilities(b"AABB", b"XXYY").unwrap();
    for pair in [
        (b'Z', b'X'),
        (b'A', b'Z'),
        (b'Z', b'Z'),
        (b'X', b'A'),
        (b'Y', b'B'),
    ] {
        assert_eq!(reuse(&d, pair), Err(Error::UnobservedSymbol));
        assert_eq!(pmi(b"AABB", b"XXYY", pair), Err(Error::UnobservedSymbol));
    }
    let e = pmi(b"AB", b"X", (0, 0)).unwrap_err();
    assert_eq!(
        e.to_string(),
        LengthMismatch { x_len: 2, y_len: 1 }.to_string()
    );
    assert!(e.source().is_some());
    assert!(Error::EmptyDistribution.source().is_none());
    assert!(Error::UnobservedSymbol.source().is_none());
    assert!(Error::EmptyDistribution.to_string().contains("nonempty"));
    assert!(Error::UnobservedSymbol.to_string().contains("unobserved"));
    assert_eq!(
        Error::from(LengthMismatch { x_len: 1, y_len: 0 }),
        Error::LengthMismatch(LengthMismatch { x_len: 1, y_len: 0 })
    );
}

#[test]
fn tiny_departures_keep_sign_and_relative_accuracy() {
    // Two-by-two laws with ad - bc = +/-1: every cell has c*N - c_x*c_y = +/-1,
    // so PMI = log2(1 +/- 1/(c_x*c_y)), about 3.4e-11 bits for k = 2^17.
    let k = 1usize << 17;
    for (cells, sign) in [
        ([k + 1, k, k + 2, k + 1], 1.0),
        ([k, k + 1, k + 1, k + 2], -1.0),
    ] {
        let mut x = Vec::new();
        let mut y = Vec::new();
        for (i, &c) in cells.iter().enumerate() {
            x.extend(std::iter::repeat_n((i / 2) as u8, c));
            y.extend(std::iter::repeat_n((i % 2) as u8, c));
        }
        let d = joint_probabilities(&x, &y).unwrap();
        for (i, (a, b)) in [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter().enumerate() {
            let (c, n, cx, cy) = counts(&x, &y, (a, b));
            let diagonal = if i == 0 || i == 3 { sign } else { -sign };
            assert_eq!(c * n, (cx * cy).wrapping_add_signed(diagonal as i128));
            let expected = (diagonal / (cx * cy) as f64).ln_1p() / std::f64::consts::LN_2;
            let actual = reuse(&d, (a, b)).unwrap();
            assert_eq!(actual.signum(), diagonal);
            assert!(
                (actual - expected).abs() <= expected.abs() * 1e-12,
                "{actual:e} vs {expected:e}"
            );
        }
    }
}

#[test]
fn independent_high_precision_fixtures() {
    let mut rows = 0;
    let mut tiny = 0;
    let mut cached: Option<(&str, Vec<u8>, Vec<u8>)> = None;
    for line in include_str!("data/pointwise.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<_> = line.split('\t').collect();
        if cached.as_ref().is_none_or(|(table, _, _)| *table != f[0]) {
            let mut x = Vec::new();
            let mut y = Vec::new();
            if f[0] != "-" {
                for cell in f[0].split(',') {
                    let c: Vec<_> = cell.split(':').collect();
                    let count: usize = c[2].parse().unwrap();
                    x.extend(std::iter::repeat_n(c[0].parse::<u8>().unwrap(), count));
                    y.extend(std::iter::repeat_n(c[1].parse::<u8>().unwrap(), count));
                }
            }
            cached = Some((f[0], x, y));
        }
        let (_, x, y) = cached.as_ref().unwrap();
        let q: Vec<u8> = f[1].split(':').map(|v| v.parse().unwrap()).collect();
        let pair = (q[0], q[1]);
        let u: Vec<usize> = f[2].split(':').map(|v| v.parse().unwrap()).collect();
        let (mut x, mut y) = (x.clone(), y.clone());
        x.extend(std::iter::repeat_n(0, u[0]));
        y.extend(std::iter::repeat_n(0, u[1]));
        let byte = pmi(&x, &y, pair);
        match f[3] {
            "LengthMismatch" => {
                assert_eq!(
                    byte,
                    Err(Error::LengthMismatch(LengthMismatch {
                        x_len: x.len(),
                        y_len: y.len()
                    }))
                );
                rows += 1;
                continue;
            }
            "EmptyDistribution" => assert_eq!(byte, Err(Error::EmptyDistribution)),
            "UnobservedSymbol" => assert_eq!(byte, Err(Error::UnobservedSymbol)),
            "-inf" => assert_eq!(byte, Ok(f64::NEG_INFINITY)),
            text => {
                let expected: f64 = text.parse().unwrap();
                let actual = byte.unwrap();
                assert!((actual - expected).abs() <= 1e-12, "{line}: {actual:e}");
                if expected == 0.0 {
                    assert_eq!(actual.to_bits(), 0.0_f64.to_bits(), "{line}");
                } else {
                    assert_eq!(actual.signum(), expected.signum(), "{line}");
                }
                if f[4] == "1" {
                    assert!(
                        (actual - expected).abs() <= expected.abs() * 1e-12,
                        "{line}: {actual:e}"
                    );
                    tiny += 1;
                }
            }
        }
        let d = joint_probabilities(&x, &y).unwrap();
        let reused = reuse(&d, pair);
        assert_eq!(reused.map(f64::to_bits), byte.map(f64::to_bits), "{line}");
        rows += 1;
    }
    assert_eq!(rows, 1539);
    assert!(tiny >= 20);
}

fn unzip(pairs: Vec<(u8, u8)>) -> (Vec<u8>, Vec<u8>) {
    pairs.into_iter().unzip()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: RngSeed::Fixed(20261203),
        ..ProptestConfig::default()
    })]

    // I(X;Y) = sum over observed pairs of p(a,b) * PMI(a,b).
    #[test]
    fn mutual_information_is_mean_pmi(pairs in prop::collection::vec((0u8..6, 0u8..6), 1..200)) {
        let (x, y) = unzip(pairs);
        let d = joint_probabilities(&x, &y).unwrap();
        let mean: f64 = d.probabilities().map(|(pair, p)| p * reuse(&d, pair).unwrap()).sum();
        close(mean, mutual_information(&x, &y).unwrap());
    }

    // Classification, sign, bound, swap, relabeling, reuse and scaling for one
    // query, with exact integer expectations derived from the slices.
    #[test]
    fn query_identities(
        pairs in prop::collection::vec((0u8..5, 0u8..5), 1..160),
        a in 0u8..6, b in 0u8..6, shift in any::<u8>(), mask in any::<u8>(),
    ) {
        let (x, y) = unzip(pairs);
        let (c, n, cx, cy) = counts(&x, &y, (a, b));
        let value = pmi(&x, &y, (a, b));
        let d = joint_probabilities(&x, &y).unwrap();
        prop_assert_eq!(reuse(&d, (a, b)).map(f64::to_bits), value.map(f64::to_bits));
        // PMI_xy(a,b) = PMI_yx(b,a), bit for bit.
        prop_assert_eq!(pmi(&y, &x, (b, a)).map(f64::to_bits), value.map(f64::to_bits));
        // Bijective relabeling of each coordinate, with the query relabeled too.
        let rx: Vec<u8> = x.iter().map(|v| v.wrapping_add(shift)).collect();
        let ry: Vec<u8> = y.iter().map(|v| v ^ mask).collect();
        let relabeled = pmi(&rx, &ry, (a.wrapping_add(shift), b ^ mask));
        prop_assert_eq!(relabeled.map(f64::to_bits), value.map(f64::to_bits));
        if cx == 0 || cy == 0 {
            prop_assert_eq!(value, Err(Error::UnobservedSymbol));
            return Ok(());
        }
        let value = value.unwrap();
        if c == 0 {
            prop_assert_eq!(value, f64::NEG_INFINITY);
            return Ok(());
        }
        // Sign decided exactly by c*N against c_x*c_y; zero is positive zero.
        match (c * n).cmp(&(cx * cy)) {
            std::cmp::Ordering::Equal => prop_assert_eq!(value.to_bits(), 0.0_f64.to_bits()),
            std::cmp::Ordering::Greater => prop_assert!(value > 0.0),
            std::cmp::Ordering::Less => prop_assert!(value < 0.0),
        }
        close(value, ((c * n) as f64 / (cx * cy) as f64).log2());
        // PMI <= min(-log2 p_x(a), -log2 p_y(b)), with equality when one
        // coordinate determines the other for this pair.
        let hx = (n as f64 / cx as f64).log2();
        let hy = (n as f64 / cy as f64).log2();
        prop_assert!(value <= hx.min(hy) + 1e-12);
        if c == cy {
            close(value, hx);
        }
        if c == cx {
            close(value, hy);
        }
        // Repeating the whole sample scales every count and preserves PMI.
        let x3 = [x.as_slice(), &x, &x].concat();
        let y3 = [y.as_slice(), &y, &y].concat();
        close(pmi(&x3, &y3, (a, b)).unwrap(), value);
    }

    // Every pair of an exact product law has PMI exactly (positive) zero.
    #[test]
    fn product_laws_are_exactly_zero(
        rs in prop::collection::vec(1usize..6, 1..5),
        ss in prop::collection::vec(1usize..6, 1..5),
        offset in any::<u8>(),
    ) {
        let mut x = Vec::new();
        let mut y = Vec::new();
        for (i, &r) in rs.iter().enumerate() {
            for (j, &s) in ss.iter().enumerate() {
                x.extend(std::iter::repeat_n((i as u8).wrapping_add(offset), r * s));
                y.extend(std::iter::repeat_n(j as u8 * 7, r * s));
            }
        }
        let d = joint_probabilities(&x, &y).unwrap();
        for i in 0..rs.len() {
            for j in 0..ss.len() {
                let value = reuse(&d, ((i as u8).wrapping_add(offset), j as u8 * 7)).unwrap();
                prop_assert_eq!(value.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}
