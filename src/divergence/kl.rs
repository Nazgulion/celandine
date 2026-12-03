use super::EmptyDistribution;
use crate::distribution::Distribution;
use crate::numeric::{CompensatedSum, divergence_term};
use std::f64::consts::LN_2;

#[doc = include_str!("../../docs/divergence/kl.md")]
///
/// # Errors
/// Returns [`EmptyDistribution`] if either input is empty, including both.
///
/// ```
/// use celandine::divergence::kl_divergence;
/// assert_eq!(kl_divergence(b"AB", b"BA")?, 0.0);
/// assert_eq!(kl_divergence(b"A", b"AB")?, 1.0);
/// assert_eq!(kl_divergence(b"AB", b"A")?, f64::INFINITY);
/// # Ok::<(), celandine::divergence::EmptyDistribution>(())
/// ```
pub fn kl_divergence(p: &[u8], q: &[u8]) -> Result<f64, EmptyDistribution> {
    if p.is_empty() || q.is_empty() {
        return Err(EmptyDistribution);
    }
    kl_divergence_distribution(&Distribution::from_bytes(p), &Distribution::from_bytes(q))
}

/// Kullback–Leibler divergence `D(P||Q)` in bits, reusing two count tables.
///
/// Computes `sum_i p_i*log2(p_i/q_i)` over bytes observed in `P`. The first
/// argument is the reference law `P`; the second is the law `Q` it is compared
/// against, so swapping arguments generally changes the result. Returns positive
/// infinity when `P` observes a byte that `Q` never does, and positive zero for
/// equal laws. Sample sizes may differ. Nothing is smoothed.
///
/// Evaluates nonnegative terms `A*ln(A/B)-A+B` from exact `u128` count products
/// `A=a*m`, `B=b*n`, so equal laws give exact zero and tiny divergences are not
/// lost to cancellation. Uses `O(256)` time, constant auxiliary storage and no
/// heap allocation. See [`kl_divergence`] for history, interpretation and limits.
///
/// # Errors
/// Returns [`EmptyDistribution`] if either law is empty, including both.
///
/// ```
/// use celandine::distribution::Distribution;
/// use celandine::divergence::kl_divergence_distribution;
/// let p = Distribution::from_bytes(b"AAAB");
/// let q = Distribution::from_bytes(b"AB");
/// let d = kl_divergence_distribution(&p, &q)?;
/// assert!((d - (0.75 * 1.5_f64.log2() + 0.25 * 0.5_f64.log2())).abs() < 1e-12);
/// # Ok::<(), celandine::divergence::EmptyDistribution>(())
/// ```
pub fn kl_divergence_distribution(
    p: &Distribution,
    q: &Distribution,
) -> Result<f64, EmptyDistribution> {
    if p.is_empty() || q.is_empty() {
        return Err(EmptyDistribution);
    }
    // Scaling p_i = a/n and q_i = b/m by n*m gives integers A = a*m and B = b*n.
    // Each product, and n*m itself, fits u128 for <=64-bit usize.
    let n = p.sample_size() as u128;
    let m = q.sample_size() as u128;
    let mut sum = CompensatedSum::default();
    let mut matched = 0u128;
    for (&a, &b) in p.histogram().counts().iter().zip(q.histogram().counts()) {
        if a == 0 {
            continue;
        }
        if b == 0 {
            // P observes a byte that Q assigns probability zero.
            return Ok(f64::INFINITY);
        }
        let (scaled_p, scaled_q) = (a as u128 * m, b as u128 * n);
        matched += scaled_q;
        sum.add(divergence_term(scaled_p, scaled_q));
    }
    // sum_i (B-A) = 0 over all bytes, so adding it leaves D unchanged and makes
    // every term nonnegative. Bytes absent from P contribute their B exactly.
    sum.add((n * m - matched) as f64);
    let result = sum.value() / (n * m) as f64 / LN_2;
    Ok(if result == 0.0 { 0.0 } else { result })
}
