use crate::distribution::{JointDistribution, LengthMismatch, joint_probabilities};
use crate::numeric::{CompensatedSum, divergence_term};
use std::f64::consts::LN_2;

#[doc = include_str!("../../docs/information/mutual.md")]
///
/// # Errors
/// Returns [`LengthMismatch`] for unequal lengths, including one empty input.
///
/// ```
/// use celandine::information::mutual_information;
/// assert_eq!(mutual_information(b"AABB", b"XYXY")?, 0.0);
/// assert!((mutual_information(b"AABB", b"XXYY")? - 1.0).abs() < 1e-12);
/// # Ok::<(), celandine::distribution::LengthMismatch>(())
/// ```
pub fn mutual_information(x: &[u8], y: &[u8]) -> Result<f64, LengthMismatch> {
    Ok(mutual_information_distribution(&joint_probabilities(x, y)?))
}

/// Shared information in an existing joint byte law, in bits per pair.
///
/// Computes `sum p(a,b)*log2(p(a,b)/(p_x(a)*p_y(b)))`, using exact integer
/// marginals and a stable nonnegative divergence decomposition. Four equally
/// frequent pairs AX, AY, BX, BY give zero; equally frequent AX and BY give one
/// bit. Empty laws and laws with a constant coordinate return positive zero.
///
/// Takes `O(s+256)` time for s observed pairs, two fixed 256-count histograms,
/// and no new heap allocation. See [`mutual_information`] for numerical details,
/// bounds, interpretation and finite-sample limitations.
///
/// ```
/// use celandine::{distribution::joint_probabilities, information::mutual_information_distribution};
/// let d = joint_probabilities(b"AABB", b"XXYY")?;
/// assert!((mutual_information_distribution(&d) - 1.0).abs() < 1e-12);
/// # Ok::<(), celandine::distribution::LengthMismatch>(())
/// ```
pub fn mutual_information_distribution(distribution: &JointDistribution) -> f64 {
    if distribution.support_size() <= 1 {
        return 0.0;
    }
    let counts = distribution.counts();
    let mx = counts.marginal_x();
    let my = counts.marginal_y();
    let n = counts.total() as u128;
    let n_squared = n * n;
    let mut observed_product = 0u128;
    let mut sum = CompensatedSum::default();
    for ((a, b), c) in counts.counts() {
        // usize is at most 64 bits on supported targets; products fit u128.
        let joint = c as u128 * n;
        let product = mx.count(a) as u128 * my.count(b) as u128;
        observed_product += product;
        sum.add(divergence_term(joint, product));
    }
    // Absent joint cells contribute q. Their total product mass is exact, and
    // summing it avoids visiting all 65,536 possible pairs or querying the tree.
    sum.add((n_squared - observed_product) as f64);
    let result = sum.value() / n_squared as f64 / LN_2;
    if result == 0.0 { 0.0 } else { result }
}
