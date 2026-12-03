use crate::distribution::{JointDistribution, LengthMismatch, joint_probabilities};
use crate::numeric::log2_ratio_wide;
use std::{error::Error, fmt};

/// Why pointwise mutual information is undefined for a query.
///
/// Checked in this order: aligned lengths (byte form only), then a nonempty
/// law, then whether both queried bytes occur in their own coordinate. For
/// example, querying `(Z, X)` when `Z` never appears in the first input gives
/// `UnobservedSymbol`, because `p(Z,X)/(p(Z)p(X))` is `0/0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointwiseMutualInformationError {
    /// The paired byte inputs have different lengths.
    LengthMismatch(LengthMismatch),
    /// There are no aligned observations, hence no probability law.
    EmptyDistribution,
    /// The queried first byte is absent from the first coordinate, or the
    /// queried second byte from the second, so the ratio is `0/0`.
    UnobservedSymbol,
}

impl fmt::Display for PointwiseMutualInformationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch(error) => error.fmt(f),
            Self::EmptyDistribution => {
                f.write_str("pointwise mutual information requires a nonempty joint law")
            }
            Self::UnobservedSymbol => {
                f.write_str("queried byte is unobserved in its coordinate, so PMI is undefined")
            }
        }
    }
}

impl Error for PointwiseMutualInformationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::LengthMismatch(error) => Some(error),
            _ => None,
        }
    }
}

impl From<LengthMismatch> for PointwiseMutualInformationError {
    fn from(error: LengthMismatch) -> Self {
        Self::LengthMismatch(error)
    }
}

#[doc = include_str!("../../docs/information/pointwise.md")]
///
/// # Errors
/// Returns [`PointwiseMutualInformationError`]: `LengthMismatch` before counting
/// unequal inputs, then `EmptyDistribution`, then `UnobservedSymbol`.
///
/// ```
/// use celandine::information::pointwise_mutual_information as pmi;
/// assert_eq!(pmi(b"AABB", b"XXYY", (b'A', b'X'))?, 1.0);
/// assert_eq!(pmi(b"AABB", b"XYXY", (b'A', b'X'))?, 0.0);
/// assert_eq!(pmi(b"AABB", b"XXYY", (b'A', b'Y'))?, f64::NEG_INFINITY);
/// # Ok::<(), celandine::information::PointwiseMutualInformationError>(())
/// ```
pub fn pointwise_mutual_information(
    x: &[u8],
    y: &[u8],
    pair: (u8, u8),
) -> Result<f64, PointwiseMutualInformationError> {
    pointwise_mutual_information_distribution(&joint_probabilities(x, y)?, pair)
}

/// Pointwise mutual information of one byte pair in an existing joint law, in bits.
///
/// Computes `log2(p(a,b)/(p_x(a)*p_y(b))) = log2(c(a,b)*N/(c_x(a)*c_y(b)))` from
/// exact counts, where `a` is looked up in the first coordinate and `b` in the
/// second. Positive values mean the pair co-occurs more often than independent
/// marginals predict, negative values less often, and zero exactly as often.
/// A pair that never co-occurs although both bytes occur returns negative
/// infinity. The result is at most `min(-log2 p_x(a), -log2 p_y(b))`.
///
/// Both count products are exact in `u128`; a ratio near one uses `ln_1p` of
/// their exact difference, so tiny departures from independence keep their
/// sign and relative accuracy. Takes `O(s+256)` time for `s` observed pairs to
/// derive the two marginal counts, with no heap allocation. Mutual information
/// is the probability-weighted mean of PMI over observed pairs. See
/// [`pointwise_mutual_information`] for history, conventions and limits.
///
/// # Errors
/// Never returns `LengthMismatch`. Returns `EmptyDistribution` for an empty law,
/// then `UnobservedSymbol` if either queried byte is absent from its coordinate.
///
/// ```
/// use celandine::{distribution::joint_probabilities, information::pointwise_mutual_information_distribution as pmi};
/// let d = joint_probabilities(b"AAAB", b"XXXY")?;
/// assert_eq!(pmi(&d, (b'B', b'Y')), Ok(2.0));
/// assert!((pmi(&d, (b'A', b'X')).unwrap() - (4.0_f64 / 3.0).log2()).abs() < 1e-12);
/// # Ok::<(), celandine::distribution::LengthMismatch>(())
/// ```
pub fn pointwise_mutual_information_distribution(
    distribution: &JointDistribution,
    (a, b): (u8, u8),
) -> Result<f64, PointwiseMutualInformationError> {
    let counts = distribution.counts();
    let total = counts.total();
    if total == 0 {
        return Err(PointwiseMutualInformationError::EmptyDistribution);
    }
    let first = counts.marginal_x().count(a);
    let second = counts.marginal_y().count(b);
    if first == 0 || second == 0 {
        return Err(PointwiseMutualInformationError::UnobservedSymbol);
    }
    let joint = counts.count(a, b);
    if joint == 0 {
        return Ok(f64::NEG_INFINITY);
    }
    // usize is at most 64 bits on supported targets; both products fit u128.
    Ok(log2_ratio_wide(
        joint as u128 * total as u128,
        first as u128 * second as u128,
    ))
}
