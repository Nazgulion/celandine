use super::block_entropy;
use crate::profile::LengthProfile;

#[doc = include_str!("../../docs/entropy/block_profile.md")]
///
/// # Example
/// ```
/// use celandine::entropy::block_entropy_profile;
/// let h: Vec<_> = block_entropy_profile(b"AABB", 4).collect();
/// assert_eq!(h[0], 1.0);
/// assert!((h[1] - 3.0_f64.log2()).abs() < 1e-12);
/// assert_eq!(&h[2..], &[1.0, 0.0]);
/// assert_eq!(block_entropy_profile(b"AABB", usize::MAX).len(), 4);
/// assert_eq!(block_entropy_profile(b"", 8).count(), 0);
/// ```
pub fn block_entropy_profile(
    data: &[u8],
    max_order: usize,
) -> impl ExactSizeIterator<Item = f64> + DoubleEndedIterator + std::iter::FusedIterator + Clone + '_
{
    // A byte slice has length at most isize::MAX, so the exclusive endpoint fits.
    LengthProfile::new(data, 1..data.len().min(max_order) + 1, |data, n| {
        block_entropy(data, n).expect("profile lengths are strictly positive")
    })
}
