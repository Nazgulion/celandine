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

// log2(numerator/denominator) for positive integers, exactly zero when equal.
// Within a factor 1.5 of one, ln_1p of the exact integer difference keeps tiny
// departures accurate; elsewhere log2 of the rounded ratio keeps powers of two exact.
pub(crate) fn log2_ratio_wide(numerator: u128, denominator: u128) -> f64 {
    if numerator == denominator {
        return 0.0;
    }
    let difference = numerator.abs_diff(denominator);
    if difference < denominator / 2 {
        let relative = difference as f64 / denominator as f64;
        let signed = if numerator > denominator {
            relative
        } else {
            -relative
        };
        signed.ln_1p() / LN_2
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
    use super::{divergence_term, log2_ratio_wide};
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

    #[test]
    fn wide_log_ratios_keep_unit_gaps_powers_of_two_and_zero() {
        assert_eq!(log2_ratio_wide(7, 7).to_bits(), 0.0_f64.to_bits());
        let top = u128::MAX;
        assert_eq!(log2_ratio_wide(top, top).to_bits(), 0.0_f64.to_bits());
        // Products near 2^120 and 2^128 one apart round to the same f64, yet
        // log2(1 +/- 1/b) = +/-1/(b ln 2) to within a relative 1/b.
        for b in [1u128 << 120, top - 1] {
            for (a, sign) in [(b + 1, 1.0), (b - 1, -1.0)] {
                assert_eq!(a as f64, b as f64);
                let expected = sign / (b as f64 * std::f64::consts::LN_2);
                let actual = log2_ratio_wide(a, b);
                assert!(
                    (actual - expected).abs() <= expected.abs() * 1e-15,
                    "{actual:e}"
                );
            }
        }
        // Exact powers of two on either side of one, including the ratios two
        // and one half where the evaluation changes method.
        for (a, b, expected) in [
            (2, 1, 1.0),
            (1, 2, -1.0),
            (6, 3, 1.0),
            (3, 6, -1.0),
            (1 << 100, 1, 100.0),
            (1, 1 << 127, -127.0),
            (3 << 60, 3, 60.0),
        ] {
            assert_eq!(log2_ratio_wide(a, b), expected, "{a}/{b}");
        }
        // Either side of the switch at |a - b| = b/2 agrees with the definition.
        for b in [10u128, 11, 1 << 70] {
            for a in [
                b / 2 - 1,
                b / 2,
                b / 2 + 1,
                b + b / 2 - 1,
                b + b / 2,
                b + b / 2 + 1,
            ] {
                let expected = (a as f64 / b as f64).log2();
                let actual = log2_ratio_wide(a, b);
                assert!((actual - expected).abs() <= 4.0 * f64::EPSILON * expected.abs());
            }
        }
    }
}
