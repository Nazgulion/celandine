//! Test-only oracles shared by libFuzzer targets and stable seed replay.
#![forbid(unsafe_code)]

use celandine::distribution::{ByteHistogram, Distribution, ngram_counts, ngram_probabilities};
use celandine::entropy::*;
use std::f64::consts::LN_2;

// Short inputs are zero-padded rather than discarded. Every mutation is exercised.
fn word(data: &[u8], start: usize) -> u64 {
    let mut bytes = [0; 8];
    for (i, byte) in bytes.iter_mut().enumerate() {
        *byte = data.get(start + i).copied().unwrap_or(0);
    }
    u64::from_le_bytes(bytes)
}

fn close(actual: f64, expected: f64) {
    assert!(actual.is_finite() && expected.is_finite());
    assert!(
        (actual - expected).abs() <= 1e-11 * expected.abs().max(1.0),
        "actual={actual:e}, expected={expected:e}"
    );
}

fn check_distribution(d: &Distribution, counts: &[usize; 256], order: f64, base: f64) {
    let total = counts.iter().map(|&c| c as u128).sum::<u128>();
    let support = counts.iter().filter(|&&c| c != 0).count();
    assert_eq!(d.sample_size() as u128, total);
    assert_eq!(d.support_size(), support);
    assert_eq!(d.is_empty(), total == 0);
    let p: Vec<_> = counts
        .iter()
        .map(|&c| c as f64 / total.max(1) as f64)
        .collect();
    assert_eq!(d.probabilities().len(), 256);
    for (i, actual) in d.probabilities().enumerate() {
        assert_eq!(actual, p[i]);
        assert_eq!(d.probability(i as u8), p[i]);
    }
    close(p.iter().sum(), if total == 0 { 0.0 } else { 1.0 });
    let h = shannon_distribution(d);
    let h0 = hartley_entropy_distribution(d);
    let h2 = collision_entropy_distribution(d);
    let hi = min_entropy_distribution(d);
    let reference_h: f64 = p
        .iter()
        .filter(|&&p| p > 0.0)
        .map(|&p| -p * p.ln() / LN_2)
        .sum();
    close(h, reference_h);
    close(h0, (support.max(1) as f64).ln() / LN_2);
    if support > 0 {
        close(h2, -p.iter().map(|p| p * p).sum::<f64>().ln() / LN_2);
        close(hi, -p.iter().copied().fold(0.0, f64::max).ln() / LN_2);
    }
    for value in [h, h0, h2, hi] {
        assert!(value.is_finite() && (0.0..=8.0 + 1e-11).contains(&value));
        if support <= 1 {
            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
        }
    }
    assert!(hi <= h2 + 1e-11 && h2 <= h + 1e-11 && h <= h0 + 1e-11);
    assert_eq!(renyi_entropy_distribution(d, 0.0), Ok(h0));
    assert_eq!(renyi_entropy_distribution(d, 1.0), Ok(h));
    assert_eq!(renyi_entropy_distribution(d, 2.0), Ok(h2));
    assert_eq!(renyi_entropy_distribution(d, f64::INFINITY), Ok(hi));
    assert_eq!(tsallis_entropy_distribution(d, 1.0), Ok(h));
    assert_eq!(
        shannon_distribution_with_base(d, 2.0).unwrap().to_bits(),
        h.to_bits()
    );

    let renyi = renyi_entropy_distribution(d, order);
    assert_eq!(renyi.is_ok(), !order.is_nan() && order >= 0.0);
    if let Ok(value) = renyi {
        assert!(value.is_finite() && value >= 0.0);
        assert!(hi <= value + 1e-11 && value <= h0 + 1e-11);
        if support <= 1 {
            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
        } else if (0.25..=8.0).contains(&order) && (order - 1.0).abs() >= 0.01 {
            // Direct powers/logarithms are an independent, well-conditioned oracle here.
            let sum: f64 = p.iter().filter(|&&p| p > 0.0).map(|p| p.powf(order)).sum();
            close(value, sum.ln() / (1.0 - order) / LN_2);
        }
    }
    let tsallis = tsallis_entropy_distribution(d, order);
    assert_eq!(tsallis.is_ok(), order.is_finite() && order >= 0.0);
    if let Ok(value) = tsallis {
        assert!(value.is_finite() && value >= 0.0);
        assert!(value <= support.saturating_sub(1) as f64 / LN_2 + 1e-11);
        if support <= 1 {
            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
        } else if (0.0..=8.0).contains(&order) && (order - 1.0).abs() >= 0.01 {
            let sum: f64 = p.iter().filter(|&&p| p > 0.0).map(|p| p.powf(order)).sum();
            close(value, (1.0 - sum) / (order - 1.0) / LN_2);
        }
    }
    let scaled = shannon_distribution_with_base(d, base);
    assert_eq!(scaled.is_ok(), base.is_finite() && base > 1.0);
    if let Ok(value) = scaled {
        assert!(value.is_finite() && value >= 0.0);
        // Compare in nats so bases immediately above one do not magnify the tolerance.
        close(value * base.ln(), reference_h * LN_2);
        if support <= 1 {
            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
        }
    }
}

/// Two little-endian f64 bit patterns followed by at most 4096 input bytes.
pub fn byte_entropy(input: &[u8]) {
    let order = f64::from_bits(word(input, 0));
    let base = f64::from_bits(word(input, 8));
    let data = &input[input.len().min(16)..input.len().min(4112)];
    // Sorting/run counting is independent of the library's direct histogram tally.
    let mut sorted = data.to_vec();
    sorted.sort_unstable();
    let mut counts = [0; 256];
    for run in sorted.chunk_by(|a, b| a == b) {
        counts[run[0] as usize] = run.len();
    }
    let d = Distribution::from_bytes(data);
    assert_eq!(d.histogram().counts(), &counts);
    check_distribution(&d, &counts, order, base);
    for (direct, reused) in [
        (shannon(data), shannon_distribution(&d)),
        (hartley_entropy(data), hartley_entropy_distribution(&d)),
        (collision_entropy(data), collision_entropy_distribution(&d)),
        (min_entropy(data), min_entropy_distribution(&d)),
    ] {
        assert_eq!(direct.to_bits(), reused.to_bits());
    }
    assert_eq!(
        renyi_entropy(data, order),
        renyi_entropy_distribution(&d, order)
    );
    assert_eq!(
        tsallis_entropy(data, order),
        tsallis_entropy_distribution(&d, order)
    );
    assert_eq!(
        shannon_with_base(data, base),
        shannon_distribution_with_base(&d, base)
    );
}

/// Two f64 bit patterns followed by up to 256 little-endian u64 counts.
pub fn count_entropy(input: &[u8]) {
    let order = f64::from_bits(word(input, 0));
    let base = f64::from_bits(word(input, 8));
    let counts = std::array::from_fn(|i| word(input, 16 + 8 * i) as usize);
    let exact_total: u128 = counts.iter().map(|&c| c as u128).sum();
    let result = ByteHistogram::try_from_counts(counts);
    assert_eq!(result.is_ok(), exact_total <= usize::MAX as u128);
    if let Ok(histogram) = result {
        assert_eq!(histogram.counts(), &counts);
        check_distribution(&Distribution::from_counts(histogram), &counts, order, base);
    }
}

/// A little-endian u64 block length followed by at most 512 bytes.
pub fn ngrams(input: &[u8]) {
    let n = word(input, 0) as usize;
    let data = &input[input.len().min(8)..input.len().min(520)];
    let blocks = celandine::transforms::ngrams(data, n);
    let counts = ngram_counts(data, n);
    let distribution = ngram_probabilities(data, n);
    assert_eq!(blocks.is_ok(), n > 0);
    assert_eq!(counts.is_ok(), n > 0);
    assert_eq!(distribution.is_ok(), n > 0);
    if n == 0 {
        return;
    }
    let blocks = blocks.unwrap();
    let counts = counts.unwrap();
    let d = distribution.unwrap();
    let total = if n > data.len() {
        0
    } else {
        data.len() - n + 1
    };
    // Explicit positions and sorted runs, rather than windows plus a tree map.
    let mut expected: Vec<_> = (0..total).map(|i| &data[i..i + n]).collect();
    assert_eq!(blocks.len(), total);
    for (actual, expected) in blocks.clone().zip(&expected) {
        assert_eq!(actual, *expected);
        assert_eq!(actual.as_ptr(), expected.as_ptr());
    }
    assert!(blocks.rev().eq(expected.iter().rev().copied()));
    expected.sort_unstable();
    let runs: Vec<_> = expected
        .chunk_by(|a, b| a == b)
        .map(|run| (run[0], run.len()))
        .collect();
    assert_eq!(counts.total(), total);
    assert_eq!(counts.ngram_len(), n);
    assert_eq!(counts.is_empty(), total == 0);
    assert_eq!(counts.support_size(), runs.len());
    assert_eq!(counts.counts().collect::<Vec<_>>(), runs);
    assert_eq!(d.counts(), &counts);
    assert_eq!(d.sample_size(), total);
    assert_eq!(d.ngram_len(), n);
    assert_eq!(d.support_size(), runs.len());
    assert_eq!(d.is_empty(), total == 0);
    assert_eq!(d.probabilities().len(), runs.len());
    for ((block, p), &(expected, count)) in d.probabilities().zip(&runs) {
        assert_eq!(block, expected);
        assert_eq!(counts.count(block), count);
        assert_eq!(d.probability(block), p);
        close(p, count as f64 / total as f64);
    }
    close(
        d.probabilities().map(|(_, p)| p).sum(),
        if total == 0 { 0.0 } else { 1.0 },
    );
    assert_eq!(counts.count(b""), 0);
    assert_eq!(d.probability(b"").to_bits(), 0.0_f64.to_bits());
    // Query an arbitrary prefix, including absent blocks and wrong lengths.
    let query = &data[..data.len().min(data.first().copied().unwrap_or(0) as usize)];
    let expected_count = expected.iter().filter(|&&block| block == query).count();
    assert_eq!(counts.count(query), expected_count);
    close(
        d.probability(query),
        expected_count as f64 / total.max(1) as f64,
    );
}

/// Mode 0: split word and bytes; modes 1/2: raw/bounded interleaved count pairs.
pub fn total_variation(input: &[u8]) {
    use celandine::divergence::{
        EmptyDistribution, total_variation_distance as tv,
        total_variation_distance_distribution as tv_distribution,
    };
    let mode = input.first().copied().unwrap_or(0) % 3;
    let mut byte_result = None;
    let (left, right) = if mode == 0 {
        let data = &input[input.len().min(9)..input.len().min(4105)];
        let split = (word(input, 1) % (data.len() as u64 + 1)) as usize;
        let (x, y) = data.split_at(split);
        byte_result = Some(tv(x, y));
        assert_eq!(tv(x, y), tv(y, x));
        let counts = |data: &[u8]| {
            let mut sorted = data.to_vec();
            sorted.sort_unstable();
            let mut table = [0usize; 256];
            for run in sorted.chunk_by(|a, b| a == b) {
                table[run[0] as usize] = run.len();
            }
            table
        };
        (counts(x), counts(y))
    } else {
        let divisor = if mode == 1 { 1 } else { 512 };
        (
            std::array::from_fn(|i| word(input, 1 + 16 * i) as usize / divisor),
            std::array::from_fn(|i| word(input, 9 + 16 * i) as usize / divisor),
        )
    };
    let n: u128 = left.iter().map(|&c| c as u128).sum();
    let m: u128 = right.iter().map(|&c| c as u128).sum();
    let p = ByteHistogram::try_from_counts(left);
    let q = ByteHistogram::try_from_counts(right);
    assert_eq!(p.is_ok(), n <= usize::MAX as u128);
    assert_eq!(q.is_ok(), m <= usize::MAX as u128);
    let (Ok(p), Ok(q)) = (p, q) else { return };
    let p = Distribution::from_counts(p);
    let q = Distribution::from_counts(q);
    let actual = tv_distribution(&p, &q);
    assert_eq!(actual, tv_distribution(&q, &p));
    if let Some(expected) = byte_result {
        assert_eq!(actual, expected);
    }
    if n == 0 || m == 0 {
        assert_eq!(actual, Err(EmptyDistribution));
        return;
    }
    let actual = actual.unwrap();
    assert!((0.0..=1.0).contains(&actual));
    assert_eq!(
        tv_distribution(&p, &p).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    // Independent overlap identity, subtracting in integers to retain tiny gaps.
    let overlap: u128 = left
        .iter()
        .zip(&right)
        .map(|(&a, &b)| ((a as u128) * m).min((b as u128) * n))
        .sum();
    let expected = (n * m - overlap) as f64 / (n * m) as f64;
    assert_eq!(actual, expected);
    // Independently evaluate half-L1 with compensated summation. An ordinary
    // 256-term sum can drift beyond the oracle tolerance even when the library
    // matches the exact rational result (retained regression-oracle-summation).
    let mut direct = 0.0;
    let mut correction = 0.0;
    for (&a, &b) in left.iter().zip(&right) {
        let term = (a as f64 / n as f64 - b as f64 / m as f64).abs() / 2.0;
        let adjusted = term - correction;
        let next = direct + adjusted;
        correction = (next - direct) - adjusted;
        direct = next;
    }
    assert!((actual - direct).abs() <= 1e-14);
}

/// Mode 0: split word and bytes; modes 1/2: raw/bounded interleaved count pairs.
pub fn jensen_shannon(input: &[u8]) {
    use celandine::divergence::{
        EmptyDistribution, jensen_shannon_distance, jensen_shannon_distance_distribution,
        jensen_shannon_divergence as js, jensen_shannon_divergence_distribution as js_distribution,
        total_variation_distance_distribution,
    };
    let mode = input.first().copied().unwrap_or(0) % 3;
    let mut byte_result = None;
    let (left, right) = if mode == 0 {
        let data = &input[input.len().min(9)..input.len().min(4105)];
        let split = (word(input, 1) % (data.len() as u64 + 1)) as usize;
        let (x, y) = data.split_at(split);
        byte_result = Some(js(x, y));
        assert_eq!(js(x, y), js(y, x));
        assert_eq!(jensen_shannon_distance(x, y), js(x, y).map(f64::sqrt));
        let counts = |data: &[u8]| {
            let mut sorted = data.to_vec();
            sorted.sort_unstable();
            let mut table = [0usize; 256];
            for run in sorted.chunk_by(|a, b| a == b) {
                table[run[0] as usize] = run.len();
            }
            table
        };
        (counts(x), counts(y))
    } else {
        let divisor = if mode == 1 { 1 } else { 512 };
        (
            std::array::from_fn(|i| word(input, 1 + 16 * i) as usize / divisor),
            std::array::from_fn(|i| word(input, 9 + 16 * i) as usize / divisor),
        )
    };
    let n: u128 = left.iter().map(|&c| c as u128).sum();
    let m: u128 = right.iter().map(|&c| c as u128).sum();
    let p = ByteHistogram::try_from_counts(left);
    let q = ByteHistogram::try_from_counts(right);
    assert_eq!(p.is_ok(), n <= usize::MAX as u128);
    assert_eq!(q.is_ok(), m <= usize::MAX as u128);
    let (Ok(p), Ok(q)) = (p, q) else { return };
    let p = Distribution::from_counts(p);
    let q = Distribution::from_counts(q);
    let actual = js_distribution(&p, &q);
    assert_eq!(
        jensen_shannon_distance_distribution(&p, &q),
        actual.map(f64::sqrt)
    );
    assert_eq!(actual, js_distribution(&q, &p));
    if let Some(expected) = byte_result {
        assert_eq!(actual, expected);
    }
    if n == 0 || m == 0 {
        assert_eq!(actual, Err(EmptyDistribution));
        return;
    }
    let actual = actual.unwrap();
    assert!((0.0..=1.0 + 1e-14).contains(&actual));
    assert_eq!(
        js_distribution(&p, &p).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    let tv = total_variation_distance_distribution(&p, &q).unwrap();
    assert!(actual <= tv + 1e-14);
    assert!(actual + 1e-14 >= tv * tv / (2.0 * LN_2));
    if tv > 0.0 {
        assert!(actual > 0.0);
    }
    if left.iter().zip(&right).all(|(&a, &b)| a == 0 || b == 0) {
        assert_eq!(actual, 1.0);
    }
    // Independent entropy-of-mixture identity; pairwise summation limits the
    // oracle's accumulated roundoff. Absolute tolerance is not a tiny-J oracle.
    let a: Vec<_> = left.iter().map(|&c| c as f64 / n as f64).collect();
    let b: Vec<_> = right.iter().map(|&c| c as f64 / m as f64).collect();
    let mixture: Vec<_> = a.iter().zip(&b).map(|(a, b)| (a + b) / 2.0).collect();
    fn pairwise(values: &[f64]) -> f64 {
        match values.len() {
            0 => 0.0,
            1 => values[0],
            n => pairwise(&values[..n / 2]) + pairwise(&values[n / 2..]),
        }
    }
    let entropy = |v: &[f64]| {
        pairwise(
            &v.iter()
                .filter(|&&x| x > 0.0)
                .map(|x| -x * x.ln() / LN_2)
                .collect::<Vec<_>>(),
        )
    };
    let reference = entropy(&mixture) - (entropy(&a) + entropy(&b)) / 2.0;
    assert!((actual - reference).abs() <= 2e-14);
}

/// A little-endian u64 block length followed by at most 64 bytes.
/// Complete profiles stay bounded; sorted explicit slices independently count blocks.
pub fn subword(input: &[u8]) {
    use celandine::complexity::{subword_complexity as p, subword_complexity_profile};
    let n = word(input, 0) as usize;
    let data = &input[input.len().min(8)..input.len().min(72)];
    fn reference(data: &[u8], n: usize) -> usize {
        if n > data.len() {
            return 0;
        }
        let mut words: Vec<_> = (0..=data.len() - n).map(|i| &data[i..i + n]).collect();
        words.sort_unstable();
        words.dedup();
        words.len()
    }
    assert_eq!(p(data, n), reference(data, n));
    let expected: Vec<_> = (0..=data.len()).map(|n| reference(data, n)).collect();
    let profile = subword_complexity_profile(data);
    assert_eq!(profile.len(), data.len() + 1);
    assert!(profile.clone().eq(expected.iter().copied()));
    assert_eq!(profile.clone().nth(n), expected.get(n).copied());
    let from_back = expected.len().checked_sub(n).and_then(|v| v.checked_sub(1));
    assert_eq!(profile.clone().nth_back(n), from_back.map(|i| expected[i]));
    assert!(profile.rev().eq(expected.iter().rev().copied()));
    let reversed: Vec<_> = data.iter().rev().copied().collect();
    let renamed: Vec<_> = data.iter().map(|b| b ^ 0xa5).collect();
    assert!(subword_complexity_profile(&reversed).eq(expected.iter().copied()));
    assert!(subword_complexity_profile(&renamed).eq(expected));
    assert_eq!(p(data, 0), 1);
    assert_eq!(p(data, usize::MAX), 0);
}

/// Up to 128 raw bytes; independent novelty parsing and label invariance.
pub fn lz76(input: &[u8]) {
    use celandine::complexity::lz76_complexity as lz;
    let data = &input[..input.len().min(128)];
    // Grow candidates until the full block is absent before its last byte.
    // This does not use the library's longest-match scan over source positions.
    fn reference(data: &[u8]) -> usize {
        let mut start = 0;
        let mut count = 0;
        while start < data.len() {
            let mut end = start + 1;
            while end < data.len()
                && data[..end - 1]
                    .windows(end - start)
                    .any(|w| w == &data[start..end])
            {
                end += 1;
            }
            count += 1;
            start = end;
        }
        count
    }
    let count = lz(data);
    assert_eq!(count, reference(data));
    assert!(count <= data.len());
    if data.len() >= 2 {
        assert!(count >= 2);
    }
    let renamed: Vec<_> = data.iter().map(|b| b ^ 0xa5).collect();
    assert_eq!(count, lz(&renamed));
    if !data.is_empty() {
        let before = lz(&data[..data.len() - 1]);
        assert!((before..=before + 1).contains(&count));
    }
}

/// Bounded raw bytes; compare counted length to a materialized stream and decode.
pub fn compression(input: &[u8]) {
    use celandine::compression::{
        CompressionRatioError, Zlib, compressed_length, compression_ratio,
    };
    let data = &input[..input.len().min(65536)];
    let stream = miniz_oxide::deflate::compress_to_vec_zlib(data, 6);
    assert_eq!(compressed_length(data, &Zlib).unwrap(), stream.len());
    assert_eq!(
        miniz_oxide::inflate::decompress_to_vec_zlib(&stream).unwrap(),
        data
    );
    if data.is_empty() {
        assert!(matches!(
            compression_ratio(data, &Zlib),
            Err(CompressionRatioError::EmptyInput)
        ));
    } else {
        assert_eq!(
            compression_ratio(data, &Zlib).unwrap(),
            stream.len() as f64 / data.len() as f64
        );
    }
}

/// Up to 1050 bytes: three u64 sizes, one u16 split selector, and at most 1024 bytes.
pub fn ncd(input: &[u8]) {
    use celandine::compression::{
        CompressionDistanceComponents as Parts, Zlib, compression_distance_components,
        normalized_compression_distance,
    };
    let mut header = [0u8; 26];
    let n = input.len().min(26);
    header[..n].copy_from_slice(&input[..n]);
    let size = |offset| u64::from_le_bytes(header[offset..offset + 8].try_into().unwrap()) as usize;
    let (a, b, c) = (size(0), size(8), size(16));
    let value = Parts { x: a, y: b, xy: c }.normalized_distance();
    if a.max(b) == 0 {
        assert!(value.is_err());
    } else {
        // Widen before signed subtraction: independent arithmetic route.
        let expected = (c as i128 - a.min(b) as i128) as f64 / a.max(b) as f64;
        assert_eq!(value.unwrap(), expected);
    }
    let data = input.get(26..).unwrap_or(&[]);
    let data = &data[..data.len().min(1024)];
    let split = usize::from(u16::from_le_bytes([header[24], header[25]])) % (data.len() + 1);
    let (x, y) = data.split_at(split);
    let enc = |bytes: &[u8]| miniz_oxide::deflate::compress_to_vec_zlib(bytes, 6).len();
    let expected = Parts {
        x: enc(x),
        y: enc(y),
        xy: enc(data),
    };
    assert_eq!(
        compression_distance_components(x, y, &Zlib).unwrap(),
        expected
    );
    let ratio = (expected.xy as i128 - expected.x.min(expected.y) as i128) as f64
        / expected.x.max(expected.y) as f64;
    assert_eq!(normalized_compression_distance(x, y, &Zlib).unwrap(), ratio);
}

/// Three u64 parameters, 32 operation bytes, then at most 256 payload bytes.
pub fn windows(input: &[u8]) {
    use celandine::transforms::{InvalidWindowParameters as Invalid, windows};
    use std::collections::VecDeque;
    let mut header = [0u8; 56];
    let n = input.len().min(56);
    header[..n].copy_from_slice(&input[..n]);
    let value = |i| u64::from_le_bytes(header[i..i + 8].try_into().unwrap()) as usize;
    let (width, step, skip) = (value(0), value(8), value(16));
    let data = input.get(56..).unwrap_or(&[]);
    let data = &data[..data.len().min(256)];
    let result = windows(data, width, step);
    if width == 0 {
        assert_eq!(result.unwrap_err(), Invalid::ZeroSize);
        return;
    }
    if step == 0 {
        assert_eq!(result.unwrap_err(), Invalid::ZeroStep);
        return;
    }
    let mut expected: VecDeque<_> = (0..data.len())
        .filter(|&i| i % step == 0 && width <= data.len() - i)
        .map(|i| &data[i..i + width])
        .collect();
    let mut actual = result.unwrap();
    assert!(actual.clone().eq(expected.iter().copied()));
    for &op in &header[24..] {
        let k = if op & 4 == 0 {
            usize::from(op >> 3)
        } else {
            skip
        };
        let wanted = match op % 4 {
            0 => expected.pop_front(),
            1 => expected.pop_back(),
            2 => {
                if k >= expected.len() {
                    expected.clear();
                    None
                } else {
                    expected.drain(..k);
                    expected.pop_front()
                }
            }
            _ => {
                if k >= expected.len() {
                    expected.clear();
                    None
                } else {
                    expected.truncate(expected.len() - k);
                    expected.pop_back()
                }
            }
        };
        let got = match op % 4 {
            0 => actual.next(),
            1 => actual.next_back(),
            2 => actual.nth(k),
            _ => actual.nth_back(k),
        };
        assert_eq!(got, wanted);
        if let (Some(got), Some(wanted)) = (got, wanted) {
            assert_eq!(got.as_ptr(), wanted.as_ptr());
        }
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual.size_hint(), (expected.len(), Some(expected.len())));
        assert!(actual.clone().eq(expected.iter().copied()));
    }
}

/// Two u64 parameters, 32 operation bytes, then at most 256 payload bytes.
pub fn blocks(input: &[u8]) {
    use celandine::transforms::{InvalidBlockSize, blocks};
    use std::collections::VecDeque;
    let mut header = [0u8; 48];
    let n = input.len().min(48);
    header[..n].copy_from_slice(&input[..n]);
    let value = |i| u64::from_le_bytes(header[i..i + 8].try_into().unwrap()) as usize;
    let (width, skip) = (value(0), value(8));
    let data = input.get(48..).unwrap_or(&[]);
    let data = &data[..data.len().min(256)];
    let result = blocks(data, width);
    if width == 0 {
        assert_eq!(result.unwrap_err(), InvalidBlockSize);
        return;
    }
    let mut expected: VecDeque<_> = (0..data.len())
        .filter(|&i| i % width == 0 && width <= data.len() - i)
        .map(|i| &data[i..i + width])
        .collect();
    let covered = expected.iter().map(|s| s.len()).sum::<usize>();
    let tail = &data[covered..];
    let mut actual = result.unwrap();
    assert_eq!(actual.remainder(), tail);
    assert!(actual.clone().eq(expected.iter().copied()));
    for &op in &header[16..] {
        let k = if op & 4 == 0 {
            usize::from(op >> 3)
        } else {
            skip
        };
        let wanted = match op % 4 {
            0 => expected.pop_front(),
            1 => expected.pop_back(),
            2 => {
                if k >= expected.len() {
                    expected.clear();
                    None
                } else {
                    expected.drain(..k);
                    expected.pop_front()
                }
            }
            _ => {
                if k >= expected.len() {
                    expected.clear();
                    None
                } else {
                    expected.truncate(expected.len() - k);
                    expected.pop_back()
                }
            }
        };
        let got = match op % 4 {
            0 => actual.next(),
            1 => actual.next_back(),
            2 => actual.nth(k),
            _ => actual.nth_back(k),
        };
        assert_eq!(got, wanted);
        if let (Some(got), Some(wanted)) = (got, wanted) {
            assert_eq!(got.as_ptr(), wanted.as_ptr());
        }
        assert_eq!(actual.remainder(), tail);
        assert_eq!(actual.remainder().as_ptr(), tail.as_ptr());
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual.size_hint(), (expected.len(), Some(expected.len())));
        assert!(actual.clone().eq(expected.iter().copied()));
    }
}

/// Mode byte, u64 alphabet size, then byte data or 256 u64 counts.
pub fn statistical_complexity(input: &[u8]) {
    use celandine::complexity::{
        StatisticalComplexityError as Error, normalized_jensen_shannon_complexity as complexity,
        normalized_jensen_shannon_complexity_distribution as reuse,
    };
    let k = word(input, 1) as usize;
    let payload = input.get(9..).unwrap_or(&[]);
    let mode = input.first().copied().unwrap_or(0) % 3;
    let d = if mode == 0 {
        Distribution::from_bytes(&payload[..payload.len().min(4096)])
    } else {
        let counts = std::array::from_fn(|i| {
            let n = word(payload, i * 8) as usize;
            if mode == 2 { n / 256 } else { n }
        });
        let total = counts.iter().map(|&c| c as u128).sum::<u128>();
        let imported = ByteHistogram::try_from_counts(counts);
        assert_eq!(imported.is_ok(), total <= usize::MAX as u128);
        let Ok(histogram) = imported else {
            return;
        };
        Distribution::from_counts(histogram)
    };
    let result = reuse(&d, k);
    if mode == 0 {
        assert_eq!(result, complexity(&payload[..payload.len().min(4096)], k));
    }
    let error = if !(2..=256).contains(&k) {
        Some(Error::InvalidAlphabetSize)
    } else if d.is_empty() {
        Some(Error::EmptyDistribution)
    } else if d.support_size() > k {
        Some(Error::AlphabetTooSmall)
    } else {
        None
    };
    if let Some(error) = error {
        assert_eq!(result, Err(error));
        return;
    }
    let c = result.unwrap();
    assert!(c.is_finite() && (0.0..=1.0 + 1e-13).contains(&c));
    let counts: Vec<_> = d
        .histogram()
        .counts()
        .iter()
        .copied()
        .filter(|&c| c > 0)
        .collect();
    if counts.len() == 1 || (counts.len() == k && counts.iter().all(|&n| n == counts[0])) {
        assert_eq!(c.to_bits(), 0.0_f64.to_bits());
    } else {
        assert!(c > 0.0);
    }
    let mut p: Vec<_> = counts
        .iter()
        .map(|&n| n as f64 / d.sample_size() as f64)
        .collect();
    p.resize(k, 0.0);
    let h = |p: &[f64]| {
        -p.iter()
            .filter(|&&x| x > 0.0)
            .map(|x| x * x.log2())
            .sum::<f64>()
    };
    let u = 1.0 / k as f64;
    let mixture: Vec<_> = p.iter().map(|p| (p + u) / 2.0).collect();
    let point_mixture: Vec<_> = (0..k).map(|i| (f64::from(i == 0) + u) / 2.0).collect();
    let log = (k as f64).log2();
    let reference =
        h(&p) / log * (h(&mixture) - (h(&p) + log) / 2.0) / (h(&point_mixture) - log / 2.0);
    assert!((c - reference).abs() < 2e-12);
    // The f64 entropy-difference oracle is intentionally only an absolute check;
    // high-precision fixtures establish tiny-value relative accuracy separately.
}

/// Decode a raw or bounded order, then compare with a sorted-block oracle.
pub fn block_entropy(input: &[u8]) {
    use celandine::entropy::block_entropy as entropy;
    let raw = word(input, 1);
    let data = input.get(9..).unwrap_or_default();
    let n = if input.first().copied().unwrap_or(0) & 1 == 0 {
        usize::try_from(raw).unwrap_or(usize::MAX)
    } else {
        (raw % (data.len() as u64 + 2)) as usize
    };
    let actual = entropy(data, n);
    if n == 0 {
        assert!(actual.is_err());
        return;
    }
    let actual = actual.unwrap();
    let mut blocks = Vec::new();
    if n <= data.len() {
        for i in 0..=data.len() - n {
            blocks.push(&data[i..i + n]);
        }
    }
    blocks.sort_unstable();
    let mut i = 0;
    let mut reference = 0.0;
    let mut support = 0;
    while i < blocks.len() {
        let mut end = i + 1;
        while end < blocks.len() && blocks[end] == blocks[i] {
            end += 1;
        }
        let p = (end - i) as f64 / blocks.len() as f64;
        reference -= p * p.ln() / LN_2;
        support += 1;
        i = end;
    }
    close(actual, reference);
    close(
        actual,
        block_entropy_distribution(&ngram_probabilities(data, n).unwrap()),
    );
    assert!(actual >= 0.0 && actual <= (support.max(1) as f64).log2() + 1e-11);
    if support <= 1 {
        assert_eq!(actual.to_bits(), 0.0_f64.to_bits());
    }
    let reverse: Vec<_> = data.iter().rev().copied().collect();
    close(actual, entropy(&reverse, n).unwrap());
    let renamed: Vec<_> = data.iter().map(|b| b.wrapping_add(137)).collect();
    close(actual, entropy(&renamed, n).unwrap());
    close(entropy(data, 1).unwrap(), shannon(data));
}

/// Raw, bounded, or small context orders checked against a matched chain rule.
pub fn conditional_order(input: &[u8]) {
    use std::collections::HashMap;
    let raw = word(input, 1);
    let data = input.get(9..).unwrap_or_default();
    let order = match input.first().copied().unwrap_or(0) % 3 {
        0 => usize::try_from(raw).unwrap_or(usize::MAX),
        1 => (raw % (data.len() as u64 + 2)) as usize,
        _ => (raw % 5) as usize,
    };
    let actual = conditional_entropy_order(data, order);
    let mut joint = HashMap::new();
    let mut context = HashMap::new();
    for t in order..data.len() {
        *joint.entry(&data[t - order..=t]).or_insert(0usize) += 1;
        *context.entry(&data[t - order..t]).or_insert(0usize) += 1;
    }
    let entropy = |counts: HashMap<&[u8], usize>| {
        let total = counts.values().sum::<usize>() as f64;
        counts
            .values()
            .map(|&c| {
                let p = c as f64 / total;
                -p * p.ln() / LN_2
            })
            .sum::<f64>()
    };
    close(actual, entropy(joint) - entropy(context));
    assert!((0.0..=8.0 + 1e-11).contains(&actual));
    assert!(actual <= shannon(&data[order.min(data.len())..]) + 1e-11);
    if order >= data.len().saturating_sub(1) {
        assert_eq!(actual.to_bits(), 0.0_f64.to_bits());
    }
    if let Some(n) = order.checked_add(1) {
        close(
            actual,
            conditional_entropy_order_distribution(&ngram_probabilities(data, n).unwrap()),
        );
    }
    let renamed: Vec<_> = data.iter().map(|b| b.wrapping_add(137)).collect();
    close(actual, conditional_entropy_order(&renamed, order));
    assert_eq!(conditional_entropy_order(data, 0), shannon(data));
}

/// Stateful bounded profiles checked against independently sorted block counts.
pub fn block_profile(input: &[u8]) {
    use std::collections::VecDeque;
    let maximum = usize::try_from(word(input, 0)).unwrap_or(usize::MAX);
    let skip = usize::try_from(word(input, 8)).unwrap_or(usize::MAX);
    let actions = input.get(16..input.len().min(32)).unwrap_or_default();
    let data = input.get(32..).unwrap_or_default();
    let mut reference = VecDeque::new();
    for n in 1..=data.len().min(maximum) {
        let mut blocks: Vec<_> = (0..=data.len() - n).map(|i| &data[i..i + n]).collect();
        blocks.sort_unstable();
        let mut entropy = 0.0;
        let mut i = 0;
        while i < blocks.len() {
            let mut end = i + 1;
            while end < blocks.len() && blocks[end] == blocks[i] {
                end += 1;
            }
            let p = (end - i) as f64 / blocks.len() as f64;
            entropy -= p * p.ln() / LN_2;
            i = end;
        }
        reference.push_back(entropy);
    }
    let compare = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => close(a, b),
        (None, None) => {}
        pair => panic!("{pair:?}"),
    };
    let mut iter = block_entropy_profile(data, maximum);
    for &action in actions {
        assert_eq!(iter.len(), reference.len());
        assert_eq!(iter.size_hint(), (reference.len(), Some(reference.len())));
        let step = if action & 8 == 0 {
            skip
        } else {
            (action >> 4) as usize
        };
        match action % 8 {
            0 => compare(iter.next(), reference.pop_front()),
            1 => compare(iter.next_back(), reference.pop_back()),
            2 | 3 => {
                let expected = if step >= reference.len() {
                    reference.clear();
                    None
                } else {
                    for _ in 0..step {
                        if action % 8 == 2 {
                            reference.pop_front();
                        } else {
                            reference.pop_back();
                        }
                    }
                    if action % 8 == 2 {
                        reference.pop_front()
                    } else {
                        reference.pop_back()
                    }
                };
                compare(
                    if action % 8 == 2 {
                        iter.nth(step)
                    } else {
                        iter.nth_back(step)
                    },
                    expected,
                );
            }
            4 => {
                let values: Vec<_> = iter.clone().collect();
                assert_eq!(values.len(), reference.len());
                for (a, &b) in values.into_iter().zip(&reference) {
                    close(a, b);
                }
            }
            5 => assert_eq!(iter.clone().count(), reference.len()),
            6 => compare(iter.clone().last(), reference.back().copied()),
            _ => {
                let values: Vec<_> = iter.clone().rev().collect();
                assert_eq!(values.len(), reference.len());
                for (a, &b) in values.into_iter().zip(reference.iter().rev()) {
                    close(a, b);
                }
            }
        }
    }
    assert_eq!(iter.len(), reference.len());
    for b in reference {
        compare(iter.next(), Some(b));
    }
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next_back(), None);
    assert_eq!(iter.nth(usize::MAX), None);
    assert_eq!(iter.nth_back(usize::MAX), None);
}

/// Aligned byte laws checked against sorted encoded pairs and direct marginals.
pub fn joint(input: &[u8]) {
    use celandine::distribution::{LengthMismatch, joint_counts, joint_probabilities};
    let payload = input.get(9..).unwrap_or_default();
    let split = if input.first().copied().unwrap_or(0) % 2 == 0 {
        (word(input, 1) % (payload.len() as u64 + 1)) as usize
    } else {
        payload.len() / 2
    };
    let (x, y) = payload.split_at(split);
    if x.len() != y.len() {
        let e = LengthMismatch {
            x_len: x.len(),
            y_len: y.len(),
        };
        assert_eq!(joint_counts(x, y), Err(e));
        assert_eq!(joint_probabilities(x, y), Err(e));
        assert_eq!(joint_entropy(x, y), Err(e));
        return;
    }
    let mut pairs: Vec<u16> = x
        .iter()
        .zip(y)
        .map(|(&a, &b)| (u16::from(a) << 8) | u16::from(b))
        .collect();
    pairs.sort_unstable();
    let mut expected = Vec::new();
    let mut i = 0;
    let mut h = 0.0;
    while i < pairs.len() {
        let mut end = i + 1;
        while end < pairs.len() && pairs[end] == pairs[i] {
            end += 1;
        }
        let count = end - i;
        let p = count as f64 / pairs.len() as f64;
        h -= p * p.ln() / LN_2;
        expected.push((((pairs[i] >> 8) as u8, pairs[i] as u8), count));
        i = end;
    }
    let d = joint_probabilities(x, y).unwrap();
    assert_eq!(d.sample_size(), x.len());
    assert_eq!(d.is_empty(), x.is_empty());
    assert_eq!(d.support_size(), expected.len());
    assert_eq!(d.counts().counts().collect::<Vec<_>>(), expected);
    let mut mx = [0usize; 256];
    let mut my = [0usize; 256];
    for &a in x {
        mx[a as usize] += 1;
    }
    for &b in y {
        my[b as usize] += 1;
    }
    assert_eq!(d.marginal_x().histogram().counts(), &mx);
    assert_eq!(d.marginal_y().histogram().counts(), &my);
    for ((a, b), count) in expected {
        assert_eq!(d.counts().count(a, b), count);
        close(d.probability(a, b), count as f64 / x.len() as f64);
    }
    close(
        d.probabilities().map(|(_, p)| p).sum(),
        if x.is_empty() { 0.0 } else { 1.0 },
    );
    close(joint_entropy_distribution(&d), h);
    assert_eq!(
        joint_entropy(x, y).unwrap().to_bits(),
        joint_entropy_distribution(&d).to_bits()
    );
    close(joint_entropy(y, x).unwrap(), h);
    close(joint_entropy(x, x).unwrap(), shannon(x));
    assert!(h >= shannon(x).max(shannon(y)) - 1e-11 && h <= shannon(x) + shannon(y) + 1e-11);
    assert!((0.0..=16.0 + 1e-11).contains(&h));
}

/// Mutual information checked by independent marginal and sorted-pair entropies.
pub fn mutual(input: &[u8]) {
    use celandine::{
        distribution::{LengthMismatch, joint_probabilities},
        information::{mutual_information, mutual_information_distribution},
    };
    let payload = input.get(9..).unwrap_or_default();
    let split = if input.first().copied().unwrap_or(0) % 2 == 0 {
        (word(input, 1) % (payload.len() as u64 + 1)) as usize
    } else {
        payload.len() / 2
    };
    let (x, y) = payload.split_at(split);
    if x.len() != y.len() {
        assert_eq!(
            mutual_information(x, y),
            Err(LengthMismatch {
                x_len: x.len(),
                y_len: y.len()
            })
        );
        return;
    }
    let mut mx = [0usize; 256];
    let mut my = [0usize; 256];
    for &a in x {
        mx[a as usize] += 1;
    }
    for &b in y {
        my[b as usize] += 1;
    }
    let entropy = |counts: &[usize]| {
        counts
            .iter()
            .filter(|&&c| c > 0)
            .map(|&c| {
                let p = c as f64 / x.len() as f64;
                -p * p.ln() / LN_2
            })
            .sum::<f64>()
    };
    let mut pairs: Vec<_> = x
        .iter()
        .zip(y)
        .map(|(&a, &b)| (u16::from(a) << 8) | u16::from(b))
        .collect();
    pairs.sort_unstable();
    let mut frequencies = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        let mut end = i + 1;
        while end < pairs.len() && pairs[i] == pairs[end] {
            end += 1;
        }
        frequencies.push(end - i);
        i = end;
    }
    let hx = entropy(&mx);
    let hy = entropy(&my);
    let expected = hx + hy - entropy(&frequencies);
    let d = joint_probabilities(x, y).unwrap();
    let actual = mutual_information_distribution(&d);
    close(actual, expected);
    assert!(actual >= 0.0 && actual <= hx.min(hy) + 1e-11);
    assert_eq!(
        actual.to_bits(),
        mutual_information(x, y).unwrap().to_bits()
    );
    close(actual, mutual_information(y, x).unwrap());
    close(mutual_information(x, x).unwrap(), hx);
    if x.is_empty()
        || mx.iter().filter(|&&c| c > 0).count() <= 1
        || my.iter().filter(|&&c| c > 0).count() <= 1
    {
        assert_eq!(actual.to_bits(), 0.0f64.to_bits());
    }
}

/// Explicit u64 alphabet followed by up to 128 bytes; short headers zero-pad.
pub fn lz76_normalized(input: &[u8]) {
    use celandine::complexity::{
        Lz76NormalizationError as Error, Lz76Summary, lz76_complexity_asymptotic,
        lz76_phrase_density,
    };
    let k = usize::try_from(word(input, 0)).unwrap_or(usize::MAX);
    let payload = input.get(8..).unwrap_or(&[]);
    let data = &payload[..payload.len().min(128)];
    // Reuse the independent substring-novelty and renaming oracle above.
    lz76(data);
    let s = Lz76Summary::from_bytes(data);
    let support = data
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    assert_eq!(s.len(), data.len());
    assert_eq!(s.support_size(), support);
    assert_eq!(
        s.phrase_count(),
        celandine::complexity::lz76_complexity(data)
    );
    let d = lz76_phrase_density(data);
    assert!((0.0..=1.0).contains(&d));
    assert_eq!(d.to_bits(), s.phrase_density().to_bits());
    let actual = lz76_complexity_asymptotic(data, k);
    assert_eq!(actual.map(f64::to_bits), s.asymptotic(k).map(f64::to_bits));
    if !(2..=256).contains(&k) {
        assert_eq!(actual, Err(Error::InvalidAlphabetSize));
    } else if support > k {
        assert_eq!(actual, Err(Error::AlphabetTooSmall));
    } else {
        let reference = if data.len() <= 1 {
            0.0
        } else {
            (s.phrase_count() as f64 * (data.len() as f64).ln())
                / ((data.len() as f64) * (k as f64).ln())
        };
        close(actual.unwrap(), reference);
    }
    let valid_k = support.max(2);
    assert!(s.asymptotic(valid_k).unwrap() >= s.asymptotic(256).unwrap());
}

/// Aligned conditional entropy checked by independent marginal and sorted-pair entropies.
pub fn conditional_pair(input: &[u8]) {
    use celandine::{
        distribution::{LengthMismatch, joint_probabilities},
        entropy::{conditional_entropy, conditional_entropy_distribution},
    };
    let payload = input.get(9..).unwrap_or_default();
    let payload = &payload[..payload.len().min(1024)];
    let split = if input.first().copied().unwrap_or(0) % 2 == 0 {
        (word(input, 1) % (payload.len() as u64 + 1)) as usize
    } else {
        payload.len() / 2
    };
    let (x, y) = payload.split_at(split);
    if x.len() != y.len() {
        assert_eq!(
            conditional_entropy(x, y),
            Err(LengthMismatch {
                x_len: x.len(),
                y_len: y.len()
            })
        );
        return;
    }
    let mut mx = [0usize; 256];
    let mut my = [0usize; 256];
    for &a in x {
        mx[a as usize] += 1;
    }
    for &b in y {
        my[b as usize] += 1;
    }
    let entropy = |counts: &[usize]| {
        counts
            .iter()
            .filter(|&&c| c > 0)
            .map(|&c| {
                let p = c as f64 / x.len() as f64;
                -p * p.ln() / LN_2
            })
            .sum::<f64>()
    };
    let mut pairs: Vec<_> = x
        .iter()
        .zip(y)
        .map(|(&a, &b)| (u16::from(a) << 8) | u16::from(b))
        .collect();
    pairs.sort_unstable();
    let mut frequencies = Vec::new();
    let mut i = 0;
    while i < pairs.len() {
        let mut end = i + 1;
        while end < pairs.len() && pairs[i] == pairs[end] {
            end += 1;
        }
        frequencies.push(end - i);
        i = end;
    }
    let hx = entropy(&mx);
    let hy = entropy(&my);
    let expected = entropy(&frequencies) - hy;
    let d = joint_probabilities(x, y).unwrap();
    let actual = conditional_entropy_distribution(&d);
    close(actual, expected);
    assert!(actual >= 0.0 && actual <= hx + 1e-11);
    assert_eq!(
        actual.to_bits(),
        conditional_entropy(x, y).unwrap().to_bits()
    );
    close(actual - conditional_entropy(y, x).unwrap(), hx - hy);
    assert_eq!(
        conditional_entropy(x, x).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
    if x.is_empty()
        || mx.iter().filter(|&&c| c > 0).count() <= 1
        || frequencies.len() == my.iter().filter(|&&c| c > 0).count()
    {
        assert_eq!(actual.to_bits(), 0.0f64.to_bits());
    }
}

/// An f64 probability, a mode byte and up to 4096 bytes or 256 u64 counts.
///
/// Checks self-information against the defining natural logarithm and the domain
/// rule, and empirical surprisal against exact counts, logarithmic bounds that
/// detect lost tiny values, count-order monotonicity and the Shannon mean.
pub fn surprisal(input: &[u8]) {
    use celandine::information::{
        EmptyDistribution, InvalidProbability, self_information, surprisal as api,
    };
    use std::num::FpCategory;
    let p = f64::from_bits(word(input, 0));
    let valid = matches!(
        p.classify(),
        FpCategory::Zero | FpCategory::Subnormal | FpCategory::Normal
    ) && (p == 0.0 || p.is_sign_positive())
        && p <= 1.0;
    match self_information(p) {
        Err(InvalidProbability) => assert!(!valid, "rejected {p:e}"),
        Ok(value) => {
            assert!(valid, "accepted {p:e}");
            assert!(value.is_sign_positive() && !value.is_nan());
            if p == 0.0 {
                assert_eq!(value, f64::INFINITY);
            } else {
                close(value, -p.ln() / LN_2);
                assert_eq!(value == 0.0, p == 1.0);
                let next = p.next_up();
                if next <= 1.0 {
                    assert!(self_information(next).unwrap() <= value);
                }
                if (p / 2.0) * 2.0 == p {
                    close(self_information(p / 2.0).unwrap(), value + 1.0);
                }
            }
        }
    }
    let payload = input.get(9..).unwrap_or_default();
    let mut counts = [0usize; 256];
    let d = if input.get(8).copied().unwrap_or(0) % 2 == 0 {
        let data = &payload[..payload.len().min(4096)];
        for &b in data {
            counts[b as usize] += 1;
        }
        let d = Distribution::from_bytes(data);
        assert_eq!(d.histogram().counts(), &counts);
        d
    } else {
        counts = std::array::from_fn(|i| word(payload, 8 * i) as usize);
        let exact: u128 = counts.iter().map(|&c| c as u128).sum();
        match ByteHistogram::try_from_counts(counts) {
            Ok(h) => Distribution::from_counts(h),
            Err(_) => return assert!(exact > usize::MAX as u128),
        }
    };
    let n: u128 = counts.iter().map(|&c| c as u128).sum();
    let mut mean = 0.0;
    for b in 0..=255u8 {
        let c = counts[b as usize] as u128;
        let result = api(b, &d);
        if n == 0 {
            assert_eq!(result, Err(EmptyDistribution));
            continue;
        }
        let value = result.unwrap();
        if c == 0 {
            assert_eq!(value, f64::INFINITY);
            continue;
        }
        if c == n {
            assert_eq!(value.to_bits(), 0.0f64.to_bits());
            continue;
        }
        assert!(value > 0.0 && value < 64.0 + 1e-9, "{value:e}");
        close(value, (n as f64 / c as f64).log2());
        close(value, self_information(d.probability(b)).unwrap());
        assert!(if 2 * c <= n {
            value >= 1.0
        } else {
            value <= 1.0
        });
        // x/ln2 <= -log2(1-x) <= x/((1-x) ln2), x=(n-c)/n: catches lost tiny values.
        let x = (n - c) as f64 / n as f64;
        assert!(
            value >= x / LN_2 * (1.0 - 1e-12),
            "{value:e} below {x:e}/ln2"
        );
        assert!(value <= x / (1.0 - x) / LN_2 * (1.0 + 1e-12));
        mean += c as f64 / n as f64 * value;
    }
    if n > 0 {
        let mut order: Vec<u8> = (0..=255).collect();
        order.sort_by_key(|&b| counts[b as usize]);
        for pair in order.windows(2) {
            assert!(api(pair[0], &d).unwrap() >= api(pair[1], &d).unwrap());
        }
        close(mean, shannon_distribution(&d));
    }
}

/// Mode 0: split word and bytes; modes 1/2: raw/bounded interleaved count pairs.
/// The first table is the reference law P, the second the comparison law Q.
pub fn kl(input: &[u8]) {
    use celandine::divergence::{
        EmptyDistribution, jensen_shannon_divergence_distribution, kl_divergence as api,
        kl_divergence_distribution as api_distribution, total_variation_distance_distribution,
    };
    fn law(counts: [usize; 256]) -> Distribution {
        Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap())
    }
    // Equal up to rounding; infinities and zeros must match exactly.
    fn same(actual: f64, expected: f64) {
        if expected.is_infinite() || expected == 0.0 {
            assert_eq!(actual.to_bits(), expected.to_bits());
        } else {
            assert!(
                (actual - expected).abs() <= 1e-12 * expected,
                "{actual:e} vs {expected:e}"
            );
        }
    }
    let mode = input.first().copied().unwrap_or(0) % 3;
    let mut byte_result = None;
    let (left, right) = if mode == 0 {
        let data = &input[input.len().min(9)..input.len().min(4105)];
        let split = (word(input, 1) % (data.len() as u64 + 1)) as usize;
        let (x, y) = data.split_at(split);
        byte_result = Some(api(x, y));
        let counts = |data: &[u8]| {
            let mut sorted = data.to_vec();
            sorted.sort_unstable();
            let mut table = [0usize; 256];
            for run in sorted.chunk_by(|a, b| a == b) {
                table[run[0] as usize] = run.len();
            }
            table
        };
        (counts(x), counts(y))
    } else {
        let divisor = if mode == 1 { 1 } else { 512 };
        (
            std::array::from_fn(|i| word(input, 1 + 16 * i) as usize / divisor),
            std::array::from_fn(|i| word(input, 9 + 16 * i) as usize / divisor),
        )
    };
    let n: u128 = left.iter().map(|&c| c as u128).sum();
    let m: u128 = right.iter().map(|&c| c as u128).sum();
    let p = ByteHistogram::try_from_counts(left);
    let q = ByteHistogram::try_from_counts(right);
    assert_eq!(p.is_ok(), n <= usize::MAX as u128);
    assert_eq!(q.is_ok(), m <= usize::MAX as u128);
    let (Ok(p), Ok(q)) = (p, q) else { return };
    let (p, q) = (Distribution::from_counts(p), Distribution::from_counts(q));
    let actual = api_distribution(&p, &q);
    if let Some(expected) = byte_result {
        assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
    }
    if n == 0 || m == 0 {
        // Emptiness is reported before any infinity, in both directions.
        assert_eq!(actual, Err(EmptyDistribution));
        assert_eq!(api_distribution(&q, &p), Err(EmptyDistribution));
        return;
    }
    let d = actual.unwrap();
    assert!(!d.is_nan() && d.is_sign_positive());
    assert_eq!(
        api_distribution(&p, &p).unwrap().to_bits(),
        0.0f64.to_bits()
    );
    let missing = (0..256).any(|i| left[i] > 0 && right[i] == 0);
    assert_eq!(d.is_infinite(), missing);
    let equal = (0..256).all(|i| left[i] as u128 * m == right[i] as u128 * n);
    assert_eq!(d == 0.0, equal);
    // Renaming byte i to 255-i in both tables preserves the divergence.
    let reversed = |t: [usize; 256]| std::array::from_fn(|i| t[255 - i]);
    same(
        api_distribution(&law(reversed(left)), &law(reversed(right))).unwrap(),
        d,
    );
    // Scaling either table by 3 leaves its law, and the divergence, unchanged.
    if 3 * n <= usize::MAX as u128 {
        same(api_distribution(&law(left.map(|c| 3 * c)), &q).unwrap(), d);
    }
    if 3 * m <= usize::MAX as u128 {
        same(api_distribution(&p, &law(right.map(|c| 3 * c))).unwrap(), d);
    }
    if missing {
        return;
    }
    // p_i/q_i <= m bounds the finite value by log2(m).
    assert!(d <= (m as f64).log2() * (1.0 + 1e-12));
    // Relative two-sided bounds that a lost tiny value would violate:
    // Pinsker, D >= 2 TV^2/ln 2, and Jensen, D <= log2(1 + chi^2), with
    // chi^2 = sum (A-B)^2/(B n m) over q>0 from exact integer differences.
    let tv = total_variation_distance_distribution(&p, &q).unwrap();
    assert!(
        d >= 2.0 * tv * tv / LN_2 * (1.0 - 1e-12),
        "{d:e} below Pinsker"
    );
    let chi2: f64 = (0..256)
        .filter(|&i| right[i] > 0)
        .map(|i| {
            let (a, b) = (left[i] as u128 * m, right[i] as u128 * n);
            let gap = a.abs_diff(b) as f64;
            gap * gap / b as f64 / (n * m) as f64
        })
        .sum();
    assert!(
        d <= chi2.ln_1p() / LN_2 * (1.0 + 1e-12),
        "{d:e} above chi-square"
    );
    // Direct signed definition with rounded probabilities (absolute tolerance only).
    let terms: Vec<f64> = (0..256)
        .filter(|&i| left[i] > 0)
        .map(|i| {
            let (pi, qi) = (left[i] as f64 / n as f64, right[i] as f64 / m as f64);
            pi * (pi / qi).ln() / LN_2
        })
        .collect();
    fn pairwise(values: &[f64]) -> f64 {
        match values.len() {
            0 => 0.0,
            1 => values[0],
            n => pairwise(&values[..n / 2]) + pairwise(&values[n / 2..]),
        }
    }
    close(d, pairwise(&terms));
    // Jensen–Shannon: J = D(P||M)/2 + D(Q||M)/2 with exact mixture counts a*m+b*n.
    if (n * m)
        .checked_mul(2)
        .is_some_and(|t| t <= usize::MAX as u128)
    {
        let mixture = law(std::array::from_fn(|i| {
            (left[i] as u128 * m + right[i] as u128 * n) as usize
        }));
        let via_kl = (api_distribution(&p, &mixture).unwrap()
            + api_distribution(&q, &mixture).unwrap())
            / 2.0;
        close(
            via_kl,
            jensen_shannon_divergence_distribution(&p, &q).unwrap(),
        );
    }
}

/// Mode 0: split word and bytes; modes 1/2: raw/bounded interleaved count pairs.
pub fn hellinger(input: &[u8]) {
    use celandine::divergence::{
        EmptyDistribution, hellinger_distance as api,
        hellinger_distance_distribution as api_distribution, kl_divergence_distribution,
        total_variation_distance_distribution,
    };
    use std::f64::consts::SQRT_2;
    fn law(counts: [usize; 256]) -> Distribution {
        Distribution::from_counts(ByteHistogram::try_from_counts(counts).unwrap())
    }
    // Equal up to rounding; exact zero must match bitwise. A result of exactly
    // one is only exact for disjoint supports (checked separately): nearly
    // disjoint laws may also round to one (retained regression-oracle-near-one).
    fn same(actual: f64, expected: f64) {
        if expected == 0.0 {
            assert_eq!(actual.to_bits(), expected.to_bits());
        } else {
            assert!(
                (actual - expected).abs() <= 1e-14 * expected,
                "{actual:e} vs {expected:e}"
            );
        }
    }
    fn pairwise(values: &[f64]) -> f64 {
        match values.len() {
            0 => 0.0,
            1 => values[0],
            n => pairwise(&values[..n / 2]) + pairwise(&values[n / 2..]),
        }
    }
    let mode = input.first().copied().unwrap_or(0) % 3;
    let mut byte_result = None;
    let (left, right) = if mode == 0 {
        let data = &input[input.len().min(9)..input.len().min(4105)];
        let split = (word(input, 1) % (data.len() as u64 + 1)) as usize;
        let (x, y) = data.split_at(split);
        byte_result = Some(api(x, y));
        assert_eq!(api(x, y).map(f64::to_bits), api(y, x).map(f64::to_bits));
        let counts = |data: &[u8]| {
            let mut sorted = data.to_vec();
            sorted.sort_unstable();
            let mut table = [0usize; 256];
            for run in sorted.chunk_by(|a, b| a == b) {
                table[run[0] as usize] = run.len();
            }
            table
        };
        (counts(x), counts(y))
    } else {
        let divisor = if mode == 1 { 1 } else { 512 };
        (
            std::array::from_fn(|i| word(input, 1 + 16 * i) as usize / divisor),
            std::array::from_fn(|i| word(input, 9 + 16 * i) as usize / divisor),
        )
    };
    let n: u128 = left.iter().map(|&c| c as u128).sum();
    let m: u128 = right.iter().map(|&c| c as u128).sum();
    let p = ByteHistogram::try_from_counts(left);
    let q = ByteHistogram::try_from_counts(right);
    assert_eq!(p.is_ok(), n <= usize::MAX as u128);
    assert_eq!(q.is_ok(), m <= usize::MAX as u128);
    let (Ok(p), Ok(q)) = (p, q) else { return };
    let (p, q) = (Distribution::from_counts(p), Distribution::from_counts(q));
    let actual = api_distribution(&p, &q);
    // Symmetric bit for bit, and the byte form matches the count form.
    assert_eq!(
        actual.map(f64::to_bits),
        api_distribution(&q, &p).map(f64::to_bits)
    );
    if let Some(expected) = byte_result {
        assert_eq!(actual.map(f64::to_bits), expected.map(f64::to_bits));
    }
    if n == 0 || m == 0 {
        assert_eq!(actual, Err(EmptyDistribution));
        return;
    }
    let h = actual.unwrap();
    // Within [0, 1] exactly, without clamping.
    assert!(!h.is_nan() && h.is_sign_positive() && h <= 1.0, "{h:e}");
    assert_eq!(
        api_distribution(&p, &p).unwrap().to_bits(),
        0.0f64.to_bits()
    );
    let equal = (0..256).all(|i| left[i] as u128 * m == right[i] as u128 * n);
    assert_eq!(h == 0.0, equal);
    let disjoint = (0..256).all(|i| left[i] == 0 || right[i] == 0);
    if disjoint {
        assert_eq!(h, 1.0);
    }
    // Renaming byte i to 255-i in both tables, and scaling either table by 3,
    // preserve both laws and therefore the distance.
    let reversed = |t: [usize; 256]| std::array::from_fn(|i| t[255 - i]);
    let r = law(reversed(left));
    same(api_distribution(&r, &law(reversed(right))).unwrap(), h);
    if 3 * n <= usize::MAX as u128 {
        same(api_distribution(&law(left.map(|c| 3 * c)), &q).unwrap(), h);
    }
    if 3 * m <= usize::MAX as u128 {
        same(api_distribution(&p, &law(right.map(|c| 3 * c))).unwrap(), h);
    }
    // Triangle inequality through the relabelled law of P.
    let via = api_distribution(&p, &r).unwrap() + api_distribution(&r, &q).unwrap();
    assert!(h <= via + 1e-15, "{h:e} > {via:e}");
    // Two-sided relative bounds that a lost tiny value would violate, from the
    // triangular discrimination T = sum (p-q)^2/(p+q) with exact integer gaps:
    // (sqrt p + sqrt q)^2 lies in [p+q, 2(p+q)], so T/4 <= H^2 <= T/2.
    let triangular: f64 = (0..256)
        .filter(|&i| left[i] > 0 || right[i] > 0)
        .map(|i| {
            let (a, b) = (left[i] as u128 * m, right[i] as u128 * n);
            let gap = a.abs_diff(b) as f64;
            // a + b can exceed u128 at 2^64-1 totals; add after conversion.
            gap * gap / (a as f64 + b as f64) / (n * m) as f64
        })
        .sum();
    let h2 = h * h;
    assert!(
        h2 >= triangular / 4.0 * (1.0 - 1e-12),
        "{h2:e} vs T={triangular:e}"
    );
    assert!(
        h2 <= triangular / 2.0 * (1.0 + 1e-12),
        "{h2:e} vs T={triangular:e}"
    );
    // Total variation sandwich: H^2 <= TV <= sqrt(2) H sqrt(1 - H^2/2).
    let tv = total_variation_distance_distribution(&p, &q).unwrap();
    assert!(h2 <= tv * (1.0 + 1e-12), "{h2:e} vs TV={tv:e}");
    let upper = SQRT_2 * h * (1.0 - h2 / 2.0).max(0.0).sqrt();
    assert!(
        tv <= upper * (1.0 + 1e-12) + 1e-15,
        "TV={tv:e} vs {upper:e}"
    );
    // Bhattacharyya form and the direct definition from rounded probabilities
    // (absolute tolerance only: both cancel near equality).
    let (pa, qb): (Vec<f64>, Vec<f64>) = (0..256)
        .map(|i| (left[i] as f64 / n as f64, right[i] as f64 / m as f64))
        .unzip();
    let bc = pairwise(&(0..256).map(|i| (pa[i] * qb[i]).sqrt()).collect::<Vec<_>>());
    close(h2, 1.0 - bc);
    let direct = pairwise(
        &(0..256)
            .map(|i| (pa[i].sqrt() - qb[i].sqrt()).powi(2))
            .collect::<Vec<_>>(),
    );
    close(h2, direct / 2.0);
    // Relative entropy bound in nats: D(P||Q) >= -2 ln(1 - H^2) >= 2 H^2.
    let d = kl_divergence_distribution(&p, &q).unwrap() * LN_2;
    // Equality holds when P is proportional to Q on P's support, and 1 - H^2
    // cancels as H nears one, so discount H^2 by its rounding error (a few ulps,
    // relative) before the logarithm amplifies it (retained
    // regression-oracle-kl-bound).
    let bound = -2.0 * (-(h2 * (1.0 - 8.0 * f64::EPSILON))).ln_1p();
    assert!(d >= bound * (1.0 - 1e-12) - 1e-15, "D={d:e} vs {bound:e}");
}

/// Mode byte, u64 split, two query bytes, then up to 1024 payload bytes.
///
/// Mode bit 0 selects the split (u64 modulo payload length plus one, or the
/// midpoint). Bits 1-2 select the query: the raw bytes, the bytes at one aligned
/// position (an observed pair), or bytes at two positions (both observed, maybe
/// never together). Classification and sign are decided from integer counts;
/// tiny values must lie between rigorous bounds of `ln(1+t)`.
pub fn pointwise(input: &[u8]) {
    use celandine::{
        distribution::{LengthMismatch, joint_probabilities},
        information::{
            PointwiseMutualInformationError as Error, mutual_information_distribution,
            pointwise_mutual_information as api,
            pointwise_mutual_information_distribution as api_distribution,
        },
    };
    let mode = input.first().copied().unwrap_or(0);
    let raw = (
        input.get(9).copied().unwrap_or(0),
        input.get(10).copied().unwrap_or(0),
    );
    let payload = input.get(11..).unwrap_or_default();
    let payload = &payload[..payload.len().min(1024)];
    let split = if mode % 2 == 0 {
        (word(input, 1) % (payload.len() as u64 + 1)) as usize
    } else {
        payload.len() / 2
    };
    let (x, y) = payload.split_at(split);
    if x.len() != y.len() {
        // Length precedes every other check, whatever the query.
        let e = Err(Error::LengthMismatch(LengthMismatch {
            x_len: x.len(),
            y_len: y.len(),
        }));
        assert_eq!(api(x, y, raw), e);
        assert_eq!(api(x, y, (x.first().copied().unwrap_or(0), 0)), e);
        return;
    }
    let n = x.len();
    let pair = match (mode >> 1) % 4 {
        1 if n > 0 => {
            let i = ((usize::from(raw.0) << 8) | usize::from(raw.1)) % n;
            (x[i], y[i])
        }
        2 if n > 0 => (x[usize::from(raw.0) % n], y[usize::from(raw.1) % n]),
        _ => raw,
    };
    let d = joint_probabilities(x, y).unwrap();
    let result = api_distribution(&d, pair);
    let bits = |r: Result<f64, Error>| r.map(f64::to_bits);
    assert_eq!(bits(api(x, y, pair)), bits(result));
    // PMI_xy(a,b) = PMI_yx(b,a), and bijective relabeling of each coordinate.
    assert_eq!(bits(api(y, x, (pair.1, pair.0))), bits(result));
    let rx: Vec<u8> = x.iter().map(|v| !v).collect();
    let ry: Vec<u8> = y.iter().map(|v| v.rotate_left(3)).collect();
    assert_eq!(
        bits(api(&rx, &ry, (!pair.0, pair.1.rotate_left(3)))),
        bits(result)
    );
    if n == 0 {
        assert_eq!(result, Err(Error::EmptyDistribution));
        return;
    }
    let (a, b) = pair;
    let total = n as u128;
    let cx = x.iter().filter(|&&v| v == a).count() as u128;
    let cy = y.iter().filter(|&&v| v == b).count() as u128;
    let c = x.iter().zip(y).filter(|&(&u, &v)| (u, v) == pair).count() as u128;
    if cx == 0 || cy == 0 {
        assert_eq!(result, Err(Error::UnobservedSymbol));
    } else if c == 0 {
        assert_eq!(result, Ok(f64::NEG_INFINITY));
    } else {
        let value = result.unwrap();
        let (top, bottom) = (c * total, cx * cy);
        match top.cmp(&bottom) {
            std::cmp::Ordering::Equal => assert_eq!(value.to_bits(), 0.0f64.to_bits()),
            std::cmp::Ordering::Greater => assert!(value > 0.0),
            std::cmp::Ordering::Less => assert!(value < 0.0),
        }
        close(value, (top as f64 / bottom as f64).log2());
        // With t = (top - bottom)/bottom > -1, t/(1+t) <= ln(1+t) <= t: both
        // bounds are relative, so a lost or inflated tiny value fails.
        let t = (top as f64 - bottom as f64) / bottom as f64;
        let nats = value * LN_2;
        let slack = 1e-12 * nats.abs();
        assert!(
            nats <= t + slack && nats >= t / (1.0 + t) - slack,
            "{nats:e} vs t={t:e}"
        );
        // Bounds: -log2 N <= PMI <= min(-log2 p_x(a), -log2 p_y(b)), with
        // equality on the right when one coordinate determines the other.
        let hx = (total as f64 / cx as f64).log2();
        let hy = (total as f64 / cy as f64).log2();
        assert!(value <= hx.min(hy) + 1e-12 * hx.max(hy).max(1.0));
        assert!(value >= -(total as f64).log2() - 1e-12 * (total as f64).log2().max(1.0));
        if c == cy {
            close(value, hx);
        }
        if c == cx {
            close(value, hy);
        }
        // Doubling every count preserves the ratio.
        let x2 = [x, x].concat();
        let y2 = [y, y].concat();
        close(api(&x2, &y2, pair).unwrap(), value);
    }
    // I(X;Y) is the probability-weighted mean of PMI over observed pairs.
    if d.support_size() <= 128 {
        let mean: f64 = d
            .counts()
            .counts()
            .map(|(pair, count)| count as f64 / n as f64 * api_distribution(&d, pair).unwrap())
            .sum();
        close(mean, mutual_information_distribution(&d));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn replay_committed_seeds() {
        for (target, check) in [
            ("byte_entropy", super::byte_entropy as fn(&[u8])),
            ("count_entropy", super::count_entropy),
            ("ngrams", super::ngrams),
            ("total_variation", super::total_variation),
            ("jensen_shannon", super::jensen_shannon),
            ("subword", super::subword),
            ("lz76", super::lz76),
            ("lz76_normalized", super::lz76_normalized),
            ("compression", super::compression),
            ("ncd", super::ncd),
            ("windows", super::windows),
            ("blocks", super::blocks),
            ("statistical_complexity", super::statistical_complexity),
            ("block_entropy", super::block_entropy),
            ("conditional_order", super::conditional_order),
            ("block_profile", super::block_profile),
            ("joint", super::joint),
            ("mutual", super::mutual),
            ("conditional_pair", super::conditional_pair),
            ("surprisal", super::surprisal),
            ("kl", super::kl),
            ("hellinger", super::hellinger),
            ("pointwise", super::pointwise),
        ] {
            let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("seeds")
                .join(target);
            let mut paths: Vec<_> = std::fs::read_dir(directory)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            paths.sort();
            assert!(!paths.is_empty(), "missing seeds for {target}");
            for path in paths {
                eprintln!("replaying {}", path.display());
                check(&std::fs::read(path).unwrap());
            }
        }
    }
}
