//! Hellinger distance H(P,Q): a symmetric metric on byte laws, from square-root probabilities.
use celandine::{
    distribution::Distribution,
    divergence::{
        hellinger_distance, hellinger_distance_distribution, total_variation_distance_distribution,
    },
};

fn show(bytes: &[u8]) -> String {
    format!("{:?}", String::from_utf8_lossy(bytes))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "Hellinger distance H(P,Q) = sqrt( sum over bytes i of (sqrt(p_i) - sqrt(q_i))^2 / 2 )."
    );
    println!(
        "p_i, q_i are the relative frequencies of byte i in each sample; sample sizes may differ."
    );
    println!("H is dimensionless, between 0 (same law) and 1 (no byte in common), and symmetric.");
    println!("Equivalently H^2 = 1 - BC, where BC = sum sqrt(p_i*q_i) measures overlap.\n");

    // Edit these samples and rerun to compare other byte compositions.
    for (p, q) in [
        (&b"AAAB"[..], &b"AB"[..]),
        (b"AB", b"AAAB"),
        (b"A", b"AB"),
        (b"A", b"ABCD"),
        (b"AAAB", b"AAAAAABB"),
        (b"AAA", b"BB"),
    ] {
        println!(
            "P = {:<10} Q = {:<10} H = {:.6}",
            show(p),
            show(q),
            hellinger_distance(p, q)?
        );
    }
    println!("Swapping P and Q never changes H. Proportional samples (AAAB vs AAAAAABB) are the");
    println!("same law, so H = 0; samples with no byte in common give exactly 1.\n");

    // Reuse count tables to show the intermediate square roots for one pair.
    let p = Distribution::from_bytes(b"AAAB");
    let q = Distribution::from_bytes(b"AB");
    let bc: f64 = (0..=255u8)
        .map(|b| (p.probability(b) * q.probability(b)).sqrt())
        .sum();
    let h = hellinger_distance_distribution(&p, &q)?;
    println!("AAAB vs AB: sqrt(p) = (0.866025, 0.5), sqrt(q) = (0.707107, 0.707107).");
    println!(
        "Bhattacharyya coefficient BC = {bc:.6}; H^2 = 1 - BC = {:.6}; H = {h:.6}.",
        1.0 - bc
    );
    let tv = total_variation_distance_distribution(&p, &q)?;
    println!(
        "Total variation sits between H^2 and sqrt(1 - BC^2): {:.6} <= {tv:.6} <= {:.6}.",
        h * h,
        (1.0 - bc * bc).sqrt()
    );

    println!("\nConventions: some texts omit the 1/sqrt(2) (range [0, sqrt 2]) or report H^2.");
    println!("Empty samples are errors:");
    println!(
        "  P = \"AB\", Q = \"\": {}",
        hellinger_distance(b"AB", b"").unwrap_err()
    );
    Ok(())
}
