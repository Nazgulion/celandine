//! Pointwise mutual information of single byte pairs in aligned samples.
use celandine::{
    distribution::joint_probabilities,
    information::{
        mutual_information_distribution, pointwise_mutual_information,
        pointwise_mutual_information_distribution,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Pointwise mutual information of one pair (a, b) of aligned bytes:");
    println!(
        "  PMI(a,b) = log2(p(a,b) / (p_x(a) * p_y(b))) = log2(c(a,b)*N / (c_x(a)*c_y(b))) bits."
    );
    println!("  p(a,b): share of positions holding a in the first input and b in the second;");
    println!("  p_x(a), p_y(b): shares of a in the first input and b in the second; N pairs.");
    println!("  > 0: together more often than independent frequencies predict; < 0: less often;");
    println!("  0: exactly as often; -inf: both bytes occur but never together.");
    println!();
    // Edit these aligned samples and rerun to inspect other pairs.
    let x = b"AAAB";
    let y = b"XXYX";
    let d = joint_probabilities(x, y)?;
    println!(
        "x = {:?}, y = {:?} (N = {} pairs: AX twice, AY once, BX once)",
        String::from_utf8_lossy(x),
        String::from_utf8_lossy(y),
        d.sample_size()
    );
    let mut mean = 0.0;
    for (a, b) in [(b'A', b'X'), (b'A', b'Y'), (b'B', b'X'), (b'B', b'Y')] {
        let bits = pointwise_mutual_information_distribution(&d, (a, b))?;
        assert_eq!(
            bits.to_bits(),
            pointwise_mutual_information(x, y, (a, b))?.to_bits()
        );
        let counts = d.counts();
        println!(
            "  ({}, {}): c = {}, c_x = {}, c_y = {} -> PMI = {bits:.6} bits",
            a as char,
            b as char,
            counts.count(a, b),
            d.marginal_x().histogram().count(a),
            d.marginal_y().histogram().count(b),
        );
        if bits.is_finite() {
            mean += d.probability(a, b) * bits;
        }
    }
    let mi = mutual_information_distribution(&d);
    assert!((mean - mi).abs() < 1e-12);
    println!("Mutual information is the probability-weighted mean PMI: {mi:.6} bits/pair.");
    println!();
    for (x, y, pair, note) in [
        (
            b"AABB".as_slice(),
            b"XXYY".as_slice(),
            (b'A', b'X'),
            "ratio 2: exactly 1 bit",
        ),
        (b"AABB", b"XYXY", (b'A', b'X'), "independent: exactly 0"),
        (
            b"AAAB",
            b"XXXY",
            (b'B', b'Y'),
            "B and Y occur only together: the bound -log2(1/4)",
        ),
    ] {
        let bits = pointwise_mutual_information(x, y, pair)?;
        println!(
            "{:?} / {:?}, pair ({}, {}): {bits} bits ({note})",
            String::from_utf8_lossy(x),
            String::from_utf8_lossy(y),
            pair.0 as char,
            pair.1 as char
        );
    }
    // The pair is (first-input byte, second-input byte): swap inputs and pair together.
    assert_eq!(
        pointwise_mutual_information(x, y, (b'A', b'Y'))?,
        pointwise_mutual_information(y, x, (b'Y', b'A'))?
    );
    println!("Errors:");
    println!(
        "  unequal lengths: {}",
        pointwise_mutual_information(b"AB", b"X", (b'A', b'X')).unwrap_err()
    );
    println!(
        "  empty inputs: {}",
        pointwise_mutual_information(b"", b"", (b'A', b'X')).unwrap_err()
    );
    println!(
        "  byte Z absent from x (0/0): {}",
        pointwise_mutual_information(x, y, (b'Z', b'X')).unwrap_err()
    );
    println!("Single pairs in small samples are noisy, and no smoothing is applied;");
    println!("a positive score is an empirical association, not evidence of causation.");
    Ok(())
}
