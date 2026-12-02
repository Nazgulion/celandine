use crate::distribution::Distribution;
use crate::numeric::log2_ratio;
use std::fmt;

/// A probability that is NaN, infinite, negative or greater than one.
///
/// Self-information is defined only for probabilities in `[0, 1]`. For example,
/// `self_information(1.5)` and `self_information(f64::NAN)` return this error
/// instead of a meaningless logarithm. Nothing is clamped or renormalized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidProbability;

impl fmt::Display for InvalidProbability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("probability must be finite and within [0, 1]")
    }
}

impl std::error::Error for InvalidProbability {}

/// The distribution has no observations, so no symbol has a probability.
///
/// An empty empirical state is not a probability law: every count is zero and
/// there is no sample size to divide by. [`surprisal`] reports this instead of
/// inventing a value for any symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmptyDistribution;

impl fmt::Display for EmptyDistribution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("surprisal requires a nonempty distribution")
    }
}

impl std::error::Error for EmptyDistribution {}

#[doc = include_str!("../../docs/information/surprisal.md")]
///
/// # Errors
/// Returns [`InvalidProbability`] for NaN, infinite, negative or above-one input.
///
/// ```
/// use celandine::information::self_information;
/// assert_eq!(self_information(0.25), Ok(2.0));
/// assert_eq!(self_information(1.0), Ok(0.0));
/// assert_eq!(self_information(0.0), Ok(f64::INFINITY));
/// assert!(self_information(1.5).is_err());
/// ```
pub fn self_information(probability: f64) -> Result<f64, InvalidProbability> {
    // NaN fails every comparison, so it is rejected with the out-of-range values.
    if !(0.0..=1.0).contains(&probability) {
        return Err(InvalidProbability);
    }
    if probability == 0.0 {
        // Includes negative zero: an impossible outcome carries unbounded surprise.
        return Ok(f64::INFINITY);
    }
    let bits = -probability.log2();
    // -log2(1) is negative zero; report the certain outcome as positive zero.
    Ok(if bits == 0.0 { 0.0 } else { bits })
}

/// Surprisal of one byte under an empirical distribution, in bits.
///
/// Computes `-log2(c/n)` from the byte's exact count `c` and sample size `n`,
/// the same quantity as [`self_information`] of its empirical probability.
/// A byte observed every time returns positive zero; an unobserved byte returns
/// positive infinity, its probability under this law being zero. Shannon
/// entropy is the probability-weighted mean of these values over observed bytes.
///
/// Works from integer counts rather than a rounded probability: for a majority
/// byte the logarithm uses the exact complement `n-c`, so a tiny positive
/// surprisal survives when `c/n` rounds to one. Takes `O(1)` time with no heap
/// allocation. See [`self_information`] for history, interpretation and limits.
///
/// # Errors
/// Returns [`EmptyDistribution`] when the distribution has no observations.
///
/// ```
/// use celandine::distribution::Distribution;
/// use celandine::information::surprisal;
/// let d = Distribution::from_bytes(b"AAAB");
/// assert_eq!(surprisal(b'B', &d), Ok(2.0));
/// assert!((surprisal(b'A', &d)? - 0.4150374992788438).abs() < 1e-12);
/// assert_eq!(surprisal(b'Z', &d), Ok(f64::INFINITY));
/// # Ok::<(), celandine::information::EmptyDistribution>(())
/// ```
pub fn surprisal(symbol: u8, distribution: &Distribution) -> Result<f64, EmptyDistribution> {
    let total = distribution.sample_size();
    if total == 0 {
        return Err(EmptyDistribution);
    }
    let count = distribution.histogram().count(symbol);
    if count == 0 {
        return Ok(f64::INFINITY);
    }
    if count == total {
        return Ok(0.0);
    }
    Ok(-log2_ratio(count, total))
}
