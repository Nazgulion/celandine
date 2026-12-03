//! Kullback–Leibler divergence D(P||Q): the extra bits paid for describing P with Q.
use celandine::{
    distribution::Distribution,
    divergence::{kl_divergence, kl_divergence_distribution},
    entropy::shannon_distribution,
};

fn show(bytes: &[u8]) -> String {
    format!("{:?}", String::from_utf8_lossy(bytes))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!(
        "Kullback-Leibler divergence D(P||Q) = sum over bytes with p_i > 0 of p_i*log2(p_i/q_i)."
    );
    println!("P (FIRST argument) is the reference law the data follow; Q (SECOND) is the");
    println!("comparison law used to describe them. p_i, q_i are byte relative frequencies.");
    println!("Units: bits per symbol of P. 0 = equal laws; +inf = P observes a byte Q never does.");
    println!("Coding view: D(P||Q) = H(P,Q) - H(P), cross-entropy minus entropy.\n");

    // Edit these samples and rerun to compare other byte compositions.
    for (p, q) in [
        (&b"AAAB"[..], &b"AB"[..]),
        (b"AB", b"AAAB"),
        (b"A", b"AB"),
        (b"AB", b"A"),
        (b"A", b"ABCD"),
        (b"AAAB", b"AAAAAABB"),
    ] {
        println!(
            "P = {:<10} Q = {:<10} D(P||Q) = {:.6} bits",
            show(p),
            show(q),
            kl_divergence(p, q)?
        );
    }
    println!("Swapping P and Q changes the answer: KL divergence is asymmetric.");
    println!("Bytes only Q observes (B, C, D above) add no terms, though they dilute q_A;");
    println!("a byte only P observes (B in AB vs A) makes D infinite.");
    println!("Proportional samples (AAAB vs AAAAAABB) are the same law: exactly zero.\n");

    // Reuse count tables to explain one value through cross-entropy.
    let p = Distribution::from_bytes(b"AAAB");
    let q = Distribution::from_bytes(b"AB");
    let cross: f64 = (0..=255u8)
        .filter(|&b| p.probability(b) > 0.0)
        .map(|b| -p.probability(b) * q.probability(b).log2())
        .sum();
    let entropy = shannon_distribution(&p);
    let d = kl_divergence_distribution(&p, &q)?;
    assert!((d - (cross - entropy)).abs() < 1e-12);
    println!("AAAB coded with a code optimal for AB: H(P,Q) = {cross:.6} bits/symbol,");
    println!(
        "but the best code for AAAB needs H(P) = {entropy:.6}; the excess is D = {d:.6} bits."
    );

    println!("\nNothing is smoothed. Empty samples are errors, even when Q would miss a byte:");
    println!(
        "  P = \"AB\", Q = \"\": {}",
        kl_divergence(b"AB", b"").unwrap_err()
    );
    Ok(())
}
