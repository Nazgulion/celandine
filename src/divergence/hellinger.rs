use super::EmptyDistribution;
use crate::distribution::Distribution;
use crate::numeric::CompensatedSum;

#[doc = include_str!("../../docs/divergence/hellinger.md")]
///
/// # Errors
/// Returns [`EmptyDistribution`] if either input is empty, including both.
///
/// ```
/// use celandine::divergence::hellinger_distance;
/// assert_eq!(hellinger_distance(b"AB", b"BA")?, 0.0);
/// assert_eq!(hellinger_distance(b"AA", b"BB")?, 1.0);
/// # Ok::<(), celandine::divergence::EmptyDistribution>(())
/// ```
pub fn hellinger_distance(x: &[u8], y: &[u8]) -> Result<f64, EmptyDistribution> {
    if x.is_empty() || y.is_empty() {
        return Err(EmptyDistribution);
    }
    hellinger_distance_distribution(&Distribution::from_bytes(x), &Distribution::from_bytes(y))
}

/// Hellinger distance between two empirical byte laws, reusing their counts.
///
/// Computes `sqrt(sum_i (sqrt(p_i)-sqrt(q_i))^2 / 2)`, a dimensionless metric
/// in `[0, 1]`. It is symmetric bit for bit; equal laws return positive zero
/// and disjoint supports return exactly one. Sample sizes may differ.
///
/// Each term is evaluated as `((p_i-q_i)/(sqrt(p_i)+sqrt(q_i)))^2`, with `p_i-q_i`
/// taken from exact `u128` count products, which avoids subtracting nearly
/// equal square roots. The same pass accumulates the Bhattacharyya coefficient
/// `BC = sum_i sqrt(a_i*b_i)/sqrt(n*m)`; when `H^2 > 1/2` the result is
/// `sqrt(1-BC)`, which cannot cancel there and never exceeds one. No result is
/// clamped. Uses `O(256)` time, constant auxiliary storage and no
/// heap allocation. See [`hellinger_distance`] for history, the normalization
/// convention and limits.
///
/// # Errors
/// Returns [`EmptyDistribution`] if either law is empty, including both.
///
/// ```
/// use celandine::distribution::Distribution;
/// use celandine::divergence::hellinger_distance_distribution;
/// let p = Distribution::from_bytes(b"A");
/// let q = Distribution::from_bytes(b"AB");
/// let h = hellinger_distance_distribution(&p, &q)?;
/// assert!((h - (1.0 - 0.5_f64.sqrt()).sqrt()).abs() < 1e-12);
/// # Ok::<(), celandine::divergence::EmptyDistribution>(())
/// ```
pub fn hellinger_distance_distribution(
    p: &Distribution,
    q: &Distribution,
) -> Result<f64, EmptyDistribution> {
    if p.is_empty() || q.is_empty() {
        return Err(EmptyDistribution);
    }
    let n = p.sample_size() as u128;
    let m = q.sample_size() as u128;
    let (n_f, m_f, scale) = (n as f64, m as f64, (n * m) as f64);
    let mut sum = CompensatedSum::default();
    let mut overlap = CompensatedSum::default();
    let mut shared = false;
    for (&a, &b) in p.histogram().counts().iter().zip(q.histogram().counts()) {
        if a > 0 && b > 0 {
            // Bhattacharyya term sqrt(p_i*q_i) = sqrt(a*b)/sqrt(n*m); a*b is exact.
            shared = true;
            overlap.add(((a as u128 * b as u128) as f64).sqrt());
        }
        // p_i - q_i = (a*m - b*n)/(n*m); the products fit u128 for <=64-bit usize.
        let (left, right) = (a as u128 * m, b as u128 * n);
        if left == right {
            continue; // Equal probabilities, including bytes absent from both.
        }
        let difference = left.abs_diff(right) as f64 / scale;
        let roots = (a as f64 / n_f).sqrt() + (b as f64 / m_f).sqrt();
        let term = difference / roots;
        sum.add(term * term);
    }
    if !shared {
        // Disjoint supports are exactly maximal.
        return Ok(1.0);
    }
    // sum = 2*H^2 exactly. Near equality the difference form avoids cancellation;
    // once H^2 > 1/2 the overlap BC = 1 - H^2 is below 1/2, so 1 - BC cannot
    // cancel, and BC >= 0 keeps the result at most one.
    let squared_twice = sum.value();
    Ok(if squared_twice <= 1.0 {
        (0.5 * squared_twice).sqrt()
    } else {
        (1.0 - overlap.value() / scale.sqrt()).sqrt()
    })
}
