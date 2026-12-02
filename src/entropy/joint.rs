use crate::distribution::{JointDistribution, LengthMismatch, joint_probabilities};
use crate::numeric::entropy_bits;

#[doc = include_str!("../../docs/entropy/joint.md")]
///
/// # Errors
/// Returns [`LengthMismatch`] for unequal lengths, even if one input is empty.
///
/// ```
/// use celandine::entropy::joint_entropy;
/// assert_eq!(joint_entropy(b"AABB", b"XYXY")?, 2.0);
/// assert_eq!(joint_entropy(b"AABB", b"XXYY")?, 1.0);
/// assert_eq!(joint_entropy(b"", b"")?, 0.0);
/// # Ok::<(), celandine::distribution::LengthMismatch>(())
/// ```
pub fn joint_entropy(x: &[u8], y: &[u8]) -> Result<f64, LengthMismatch> {
    Ok(joint_entropy_distribution(&joint_probabilities(x, y)?))
}

/// Shannon entropy of an existing joint byte law, in bits per paired observation.
///
/// Computes `-sum p(a,b)*log2(p(a,b))` from exact counts. For four equally
/// frequent pairs the result is 2 bits/pair. Reuses the table in O(s) time,
/// with O(1) auxiliary space and no new heap allocation. Empty and constant-pair
/// laws return positive zero. See [`joint_entropy`] for bounds, history and limits.
///
/// ```
/// use celandine::{distribution::joint_probabilities, entropy::joint_entropy_distribution};
/// let d = joint_probabilities(b"AABB", b"XYXY")?;
/// assert_eq!(joint_entropy_distribution(&d), 2.0);
/// # Ok::<(), celandine::distribution::LengthMismatch>(())
/// ```
pub fn joint_entropy_distribution(distribution: &JointDistribution) -> f64 {
    if distribution.support_size() <= 1 {
        return 0.0;
    }
    let counts = distribution.counts().counts().map(|(_, count)| count);
    entropy_bits(counts, distribution.sample_size())
}
