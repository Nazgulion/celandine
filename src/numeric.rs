//! Shared floating-point kernels for entropy-style sums over exact counts.

use std::f64::consts::LN_2;

// Logarithm of an exact count ratio, with 0 < numerator <= denominator.
// For a majority count, subtract in integers before conversion so a small
// complement survives even when numerator/denominator rounds to one.
pub(crate) fn ln_ratio(numerator: usize, denominator: usize) -> f64 {
    if numerator > denominator / 2 {
        (-((denominator - numerator) as f64 / denominator as f64)).ln_1p()
    } else {
        (numerator as f64 / denominator as f64).ln()
    }
}

// Base-2 form of `ln_ratio`. The minority branch uses `log2` directly, so exact
// powers of two (for example 1/4 -> -2) stay exact.
pub(crate) fn log2_ratio(numerator: usize, denominator: usize) -> f64 {
    if numerator > denominator / 2 {
        (-((denominator - numerator) as f64 / denominator as f64)).ln_1p() / LN_2
    } else {
        (numerator as f64 / denominator as f64).log2()
    }
}

// Kahan summation in caller-supplied order, without an intermediate vector.
#[derive(Clone, Copy, Default)]
pub(crate) struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    pub(crate) fn add(&mut self, term: f64) {
        let adjusted = term - self.correction;
        let next = self.sum + adjusted;
        self.correction = (next - self.sum) - adjusted;
        self.sum = next;
    }

    pub(crate) fn value(self) -> f64 {
        self.sum
    }
}

pub(crate) fn compensated_sum(terms: impl Iterator<Item = f64>) -> f64 {
    let mut sum = CompensatedSum::default();
    terms.for_each(|term| sum.add(term));
    sum.value()
}

// Shannon entropy in bits of exact counts summing to `total`, visiting
// positive counts in iteration order: -sum (c/total)*log2(c/total).
// Returns positive zero when no count is positive or one count equals `total`.
pub(crate) fn entropy_bits(counts: impl Iterator<Item = usize>, total: usize) -> f64 {
    compensated_sum(
        counts
            .filter(|&count| count > 0)
            .map(|count| -(count as f64 / total as f64) * log2_ratio(count, total)),
    )
}
