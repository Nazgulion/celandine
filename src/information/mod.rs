//! Information carried by individual outcomes and shared between aligned observations.
//!
//! [`self_information`] and [`surprisal`] measure how surprising one outcome is,
//! in bits, from a probability or an empirical byte distribution.
//! [`mutual_information`] measures dependence in bits per pair, and
//! [`pointwise_mutual_information`] the dependence of one byte pair. Their
//! reusable distribution forms avoid recounting inputs. None establishes
//! causation or estimates a source's dependence without finite-sample limitations.
mod mutual;
mod pointwise;
mod surprisal;
pub use mutual::{mutual_information, mutual_information_distribution};
pub use pointwise::{
    PointwiseMutualInformationError, pointwise_mutual_information,
    pointwise_mutual_information_distribution,
};
pub use surprisal::{EmptyDistribution, InvalidProbability, self_information, surprisal};
