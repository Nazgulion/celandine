//! Self-information of probabilities and surprisal of bytes in a sample.
use celandine::{
    distribution::Distribution,
    entropy::shannon_distribution,
    information::{self_information, surprisal},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Self-information: I(p) = -log2(p) bits. Rarer outcomes carry more bits.");
    println!("p is a probability in [0, 1]; I(1) = 0 (certain), I(0) = +inf (impossible).");
    for p in [1.0, 0.5, 0.25, 0.1, 0.0] {
        println!("  p = {p:<4}: {:.6} bits", self_information(p)?);
    }
    println!(
        "  p = 1.5 : {} (rejected, never clamped)",
        self_information(1.5).unwrap_err()
    );

    println!();
    println!("Surprisal: I(b) = -log2(c_b/n) bits, from byte b's count c_b in n observations.");
    // Edit this sample and rerun to inspect other byte frequencies.
    let sample = b"AAAB";
    let d = Distribution::from_bytes(sample);
    println!(
        "Sample {:?} (n = {}):",
        String::from_utf8_lossy(sample),
        d.sample_size()
    );
    let mut mean = 0.0;
    for b in [b'A', b'B', b'Z'] {
        let bits = surprisal(b, &d)?;
        let count = d.histogram().count(b);
        println!(
            "  {:?}: count {count}, probability {:.4}, surprisal {bits:.6} bits",
            b as char,
            d.probability(b)
        );
        if count > 0 {
            mean += d.probability(b) * bits;
        }
    }
    assert!((mean - shannon_distribution(&d)).abs() < 1e-12);
    println!("Shannon entropy is the probability-weighted mean surprisal: {mean:.6} bits/byte.");
    println!("An unobserved byte is infinitely surprising under the observed frequencies only;");
    println!("no smoothing is applied, so this says nothing about rarity in the source.");

    let empty = Distribution::from_bytes(b"");
    println!("Empty sample: {}", surprisal(b'A', &empty).unwrap_err());
    Ok(())
}
