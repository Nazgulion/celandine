//! Information-theoretic measures for finite discrete byte sequences.
//!
//! Every measure is empirical: it describes the observed bytes, not an unknown
//! source, and no source model is assumed. Entropies are in bits unless a base
//! is chosen explicitly; entropy of empty input is zero by convention. Most
//! measures have a byte-slice form and a `_distribution` form that reuses
//! counts, so several metrics can share one pass over the input.
//!
//! - [`distribution`]: exact byte histograms ([`distribution::ByteHistogram`]),
//!   empirical probabilities ([`distribution::Distribution`]), overlapping
//!   n-gram counts and probabilities, and aligned byte-pair laws
//!   ([`distribution::JointDistribution`]) with exact marginals.
//! - [`entropy`]: Shannon (with [`entropy::shannon_with_base`] for other units),
//!   Hartley, Rényi, collision, min-entropy and Tsallis entropy per byte;
//!   [`entropy::block_entropy`] per overlapping n-byte block, with a lazy
//!   [`entropy::block_entropy_profile`]; [`entropy::joint_entropy`] and
//!   [`entropy::conditional_entropy`] per aligned pair; and
//!   [`entropy::conditional_entropy_order`] per byte given its preceding context.
//! - [`information`]: [`information::self_information`] of a probability and
//!   [`information::surprisal`] of a byte in an empirical law,
//!   [`information::mutual_information`] of aligned pairs, and
//!   [`information::pointwise_mutual_information`] of one aligned byte pair.
//! - [`divergence`]: total variation distance, Jensen–Shannon divergence and
//!   its square-root distance, directed Kullback–Leibler divergence
//!   [`divergence::kl_divergence`] (reference law first), and the symmetric
//!   [`divergence::hellinger_distance`] in `[0, 1]`, between two nonempty
//!   byte samples.
//! - [`complexity`]: subword complexity and its profile, LZ76 phrase counts and
//!   explicit normalizations (which can exceed one on finite inputs), and
//!   normalized Jensen–Shannon statistical complexity on a declared alphabet.
//! - [`compression`]: complete compressed lengths, compression ratios and
//!   ordered normalized compression distance through a dependency-free
//!   [`compression::Compressor`] trait; `compression-deflate` enables fixed zlib.
//! - [`transforms`]: borrowed overlapping n-grams, strided windows and adjacent
//!   fixed blocks with an inspectable tail.
//!
//! Single-byte entropies, distribution comparisons and transforms allocate no
//! heap memory; n-gram and joint count tables allocate storage for observed keys.
//!
//! ```
//! use celandine::distribution::Distribution;
//! use celandine::entropy::{shannon, shannon_distribution};
//!
//! assert_eq!(shannon(b"ABCD"), 2.0);
//! let distribution = Distribution::from_bytes(b"ABAB");
//! assert_eq!(distribution.sample_size(), 4);
//! assert_eq!(distribution.support_size(), 2);
//! assert_eq!(distribution.probability(b'A'), 0.5);
//! assert_eq!(shannon_distribution(&distribution), 1.0);
//! ```

#![forbid(unsafe_code)]

pub mod complexity;
pub mod compression;
pub mod distribution;
pub mod divergence;
pub mod entropy;
pub mod information;
pub mod transforms;

mod numeric;
mod profile;
