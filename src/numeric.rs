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

// a*ln(a/b)-a+b, for strictly positive a,b. It is nonnegative and zero at a=b.
// Mutual information and KL divergence apply it to exact scaled count products.
pub(crate) fn divergence_term(a: u128, b: u128) -> f64 {
    if a == b {
        return 0.0;
    }
    let delta = if a > b {
        (a - b) as f64 / b as f64
    } else {
        -((b - a) as f64 / b as f64)
    };
    if delta.abs() <= 0.25 {
        // (1+d)*ln(1+d)-d = sum_{k>=2} (-d)^k/[k*(k-1)].
        // The exact integer difference retains departures below f64 resolution
        // of the large products. Avoid cancellation in the quadratic result.
        let mut term = delta * delta / 2.0;
        let mut sum = term;
        for k in 3..=32 {
            term *= -delta * (k - 2) as f64 / k as f64;
            sum += term;
            if term.abs() <= f64::EPSILON * sum {
                break;
            }
        }
        b as f64 * sum
    } else {
        let difference = if a > b {
            (a - b) as f64
        } else {
            -((b - a) as f64)
        };
        a as f64 * (a as f64 / b as f64).ln() - difference
    }
}

#[cfg(test)]
mod tests {
    use super::divergence_term;
    #[test]
    fn integer_product_gaps_survive_float_rounding() {
        let base = 1u128 << 120;
        for (a, b) in [(base, base - 1), (base - 1, base)] {
            assert_eq!(a as f64, b as f64);
            // With |a-b|=1, the leading term is 1/(2b); the relative
            // remainder is below 1/b, far below f64 rounding at this scale.
            let expected = 0.5 / b as f64;
            let actual = divergence_term(a, b);
            assert!(actual > 0.0 && (actual - expected).abs() <= expected * 1e-15);
        }
    }
}
