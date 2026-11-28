//! Byte model shared by both designs.
//!
//! _Payload_ is what the specs count: signatures, seeds and digests. _Framed_
//! adds the fixed header each proof needs on the wire. Neither counts the
//! author key, the document ID or the commit digests themselves: both designs
//! ship those identically, as context or as the commits being proved.

use twinpeaks::CoverIter;

pub const DIGEST: u64 = 32;
pub const INDEX: u64 = 8;
pub const SEED: u64 = 16;
pub const SEQ_ID: u64 = 16;
pub const SIG: u64 = 64;

/// Counts of the cryptographic material in one proof or state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Material {
    pub digests: u64,
    pub seeds: u64,
    pub sigs: u64,
    /// Fixed framing: indices, sequence IDs, flags and run lengths.
    pub header: u64,
}

impl Material {
    pub fn payload(&self) -> u64 {
        self.digests * DIGEST + self.seeds * SEED + self.sigs * SIG
    }

    pub fn framed(&self) -> u64 {
        self.payload() + self.header
    }
}

impl core::ops::Add for Material {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            digests: self.digests + rhs.digests,
            seeds: self.seeds + rhs.seeds,
            sigs: self.sigs + rhs.sigs,
            header: self.header + rhs.header,
        }
    }
}

impl core::ops::AddAssign for Material {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl core::iter::Sum for Material {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::default(), |a, b| a + b)
    }
}

/// Number of blocks in the minimal aligned cover of `[pos, pos + rem)`.
pub fn cover_len(pos: u64, rem: u64) -> u64 {
    if rem == 0 {
        0
    } else {
        CoverIter::new(pos, rem).count() as u64
    }
}

/// LEB128 length of `x`.
pub fn varint_len(x: u64) -> u64 {
    u64::from((64 - x.leading_zeros()).max(1).div_ceil(7))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_len_matches_spec_bounds() {
        assert_eq!(cover_len(0, 8), 1);
        assert_eq!(cover_len(0, 7), 3);
        assert_eq!(cover_len(1, 7), 3);
        assert_eq!(cover_len(3, 0), 0);
    }

    #[test]
    fn varint_len_boundaries() {
        assert_eq!(varint_len(0), 1);
        assert_eq!(varint_len(127), 1);
        assert_eq!(varint_len(128), 2);
        assert_eq!(varint_len(u64::MAX), 10);
    }
}
