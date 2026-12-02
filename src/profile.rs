//! Lazy per-length evaluation shared by block-entropy and subword profiles.

use std::{iter::FusedIterator, ops::Range};

// Map preserves closure side effects while skipping. This iterator moves the
// length range first, so nth/nth_back/count/last never evaluate discarded
// lengths; only a returned entry is computed.
#[derive(Clone)]
pub(crate) struct LengthProfile<'a, F> {
    data: &'a [u8],
    lengths: Range<usize>,
    evaluate: F,
}

impl<'a, F> LengthProfile<'a, F> {
    pub(crate) fn new<T>(data: &'a [u8], lengths: Range<usize>, evaluate: F) -> Self
    where
        F: Fn(&'a [u8], usize) -> T,
    {
        Self {
            data,
            lengths,
            evaluate,
        }
    }
}

impl<'a, T, F: Fn(&'a [u8], usize) -> T> Iterator for LengthProfile<'a, F> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.lengths.next().map(|n| (self.evaluate)(self.data, n))
    }

    fn nth(&mut self, n: usize) -> Option<T> {
        self.lengths.nth(n).map(|n| (self.evaluate)(self.data, n))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.lengths.size_hint()
    }

    fn count(self) -> usize {
        self.lengths.len()
    }

    fn last(mut self) -> Option<T> {
        self.next_back()
    }
}

impl<'a, T, F: Fn(&'a [u8], usize) -> T> DoubleEndedIterator for LengthProfile<'a, F> {
    fn next_back(&mut self) -> Option<T> {
        self.lengths
            .next_back()
            .map(|n| (self.evaluate)(self.data, n))
    }

    fn nth_back(&mut self, n: usize) -> Option<T> {
        self.lengths
            .nth_back(n)
            .map(|n| (self.evaluate)(self.data, n))
    }
}

impl<'a, T, F: Fn(&'a [u8], usize) -> T> ExactSizeIterator for LengthProfile<'a, F> {}
impl<'a, T, F: Fn(&'a [u8], usize) -> T> FusedIterator for LengthProfile<'a, F> {}
