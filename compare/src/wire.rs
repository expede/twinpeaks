//! Concrete wire encodings, so measured sizes are real byte lengths.
//!
//! Neither encoding carries the author key, the document ID or the commit
//! digests: the receiver has those as context, or as the commits being
//! proved. Counts that the layout determines are not sent either. A decoder
//! derives them, as spec §4.1 notes for twinpeaks: "block heights are never
//! transmitted; they follow from `cover`".
//!
//! ```text
//! PeakProof  = seq_id[16] ‖ height[1] ‖ start[8] ‖ flags[1] ‖ LEB128(run)* ‖ seed[16]* ‖ hash[32]* ‖ σ[64]
//!              flags: bit 0 first_hidden, bit 1 wide_seeds; runs until they sum to 2^height
//! RangeProof = n[8] ‖ start[8] ‖ LEB128(len) ‖ hash[32]* ‖ salt[16]* ‖ σ[64]
//!              left fold first when the range does not start in the first top
//! ```

use thiserror::Error;
use twinpeaks::{NodeHash, Peak, PeakProof, PublicKey, Seed, SequenceId, Signature};

use crate::{cost::cover_len, single_root};

pub fn encode_peak_proof<R>(p: &PeakProof<R>) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        16 + 1 + 8 + 1 + 2 * p.run_lengths.len() + 16 * p.seeds.len() + 32 * p.hashes.len() + 64,
    );
    out.extend_from_slice(&p.seq_id.0);
    out.push(p.height);
    out.extend_from_slice(&p.start.to_be_bytes());
    out.push(u8::from(p.first_hidden) | (u8::from(p.wide_seeds) << 1));
    for &r in &p.run_lengths {
        leb128(&mut out, r);
    }

    for s in &p.seeds {
        out.extend_from_slice(&s.0);
    }

    for h in &p.hashes {
        out.extend_from_slice(&h.0);
    }

    out.extend_from_slice(&p.signature.0);
    out
}

pub fn decode_peak_proof<R>(
    bytes: &[u8],
    author: PublicKey,
    entries: Vec<R>,
) -> Result<PeakProof<R>, DecodeError> {
    let mut r = Reader(bytes);
    let seq_id = SequenceId(r.array()?);
    let height = r.u8()?;
    if height >= 64 {
        return Err(DecodeError::Malformed);
    }

    let start = u64::from_be_bytes(r.array()?);
    let flags = r.u8()?;
    let (first_hidden, wide_seeds) = (flags & 1 == 1, flags & 2 == 2);
    let total = 1u64 << height;
    let mut run_lengths = Vec::new();
    let (mut sum, mut pos, mut hidden) = (0u64, start, first_hidden);
    let (mut seed_count, mut hash_count) = (0u64, 0u64);
    while sum < total {
        let len = r.leb128()?;
        if len == 0 || len > total - sum {
            return Err(DecodeError::Malformed);
        }

        if hidden {
            hash_count += cover_len(pos, len);
        } else {
            seed_count += cover_len(pos, len);
        }

        run_lengths.push(len);
        sum += len;
        pos += len;
        hidden = !hidden;
    }

    if wide_seeds {
        seed_count = 1;
    }

    let seeds = (0..seed_count)
        .map(|_| r.array().map(Seed))
        .collect::<Result<_, _>>()?;
    let hashes = (0..hash_count)
        .map(|_| r.array().map(NodeHash))
        .collect::<Result<_, _>>()?;
    let signature = Signature(r.array()?);
    r.finish()?;
    Ok(PeakProof {
        author,
        seq_id,
        height,
        start,
        first_hidden,
        run_lengths,
        wide_seeds,
        seeds,
        hashes,
        entries,
        signature,
    })
}

pub fn encode_range_proof(p: &single_root::RangeProof, len: u64) -> Vec<u8> {
    let mut out =
        Vec::with_capacity(8 + 8 + 2 + 32 * (p.hashes.len() + 1) + 16 * p.salts.len() + 64);
    out.extend_from_slice(&p.n.to_be_bytes());
    out.extend_from_slice(&p.start.to_be_bytes());
    leb128(&mut out, len);
    if let Some(l) = p.left {
        out.extend_from_slice(&l.0);
    }

    for h in &p.hashes {
        out.extend_from_slice(&h.0);
    }

    for s in &p.salts {
        out.extend_from_slice(&s.0);
    }

    out.extend_from_slice(&p.signature.0);
    out
}

/// Returns the proof and the range length. `lag` is the log's protocol
/// constant; it decides which digests the proof carries.
pub fn decode_range_proof(
    bytes: &[u8],
    lag: u64,
) -> Result<(single_root::RangeProof, u64), DecodeError> {
    let mut r = Reader(bytes);
    let n = u64::from_be_bytes(r.array()?);
    let start = u64::from_be_bytes(r.array()?);
    let len = r.leb128()?;
    let end = start.checked_add(len).filter(|&b| start < b && b <= n);
    let Some(end) = end else {
        return Err(DecodeError::Malformed);
    };

    let shape = single_root::shape_lag(n, start, end, lag);
    let has_left = single_root::tops_lag(n, lag)
        .iter()
        .position(|t: &Peak| t.end_excl() > start)
        .is_some_and(|j0| j0 > 0);
    let left = has_left.then(|| r.array().map(NodeHash)).transpose()?;
    let rest = shape.digests - u64::from(has_left);
    let hashes = (0..rest)
        .map(|_| r.array().map(NodeHash))
        .collect::<Result<_, _>>()?;
    let salts = (0..shape.seeds)
        .map(|_| r.array().map(Seed))
        .collect::<Result<_, _>>()?;
    let signature = Signature(r.array()?);
    r.finish()?;
    Ok((
        single_root::RangeProof {
            n,
            start,
            left,
            hashes,
            salts,
            signature,
        },
        len,
    ))
}

fn leb128(out: &mut Vec<u8>, mut x: u64) {
    loop {
        let b = (x & 0x7f) as u8;
        x >>= 7;
        if x == 0 {
            out.push(b);
            return;
        }

        out.push(b | 0x80);
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let (head, tail) = self.0.split_at_checked(N).ok_or(DecodeError::Truncated)?;
        self.0 = tail;
        Ok(head.try_into().expect("split_at_checked gave N bytes"))
    }

    fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.array::<1>()?[0])
    }

    fn leb128(&mut self) -> Result<u64, DecodeError> {
        let mut x = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.u8()?;
            x |= u64::from(b & 0x7f)
                .checked_shl(shift)
                .ok_or(DecodeError::Malformed)?;
            if b & 0x80 == 0 {
                return Ok(x);
            }
        }

        Err(DecodeError::Malformed)
    }

    fn finish(self) -> Result<(), DecodeError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(DecodeError::TrailingBytes)
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DecodeError {
    #[error("input ended early")]
    Truncated,

    #[error("malformed field")]
    Malformed,

    #[error("bytes left after the proof")]
    TrailingBytes,
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use twinpeaks::Digest;

    fn digest(i: u64) -> Digest {
        Digest(*blake3::hash(&i.to_le_bytes()).as_bytes())
    }

    #[test]
    fn leb128_roundtrips() {
        for x in [0u64, 1, 127, 128, 300, 1 << 32, u64::MAX] {
            let mut out = Vec::new();
            leb128(&mut out, x);
            assert_eq!(Reader(&out).leb128(), Ok(x));
            assert_eq!(out.len() as u64, crate::cost::varint_len(x));
        }
    }

    #[test]
    fn range_proofs_roundtrip_at_their_shape_size() {
        for lag in [0u64, 1, 2] {
            let sk = SigningKey::from_bytes(&[3; 32]);
            let mut w = single_root::Writer::with_lag(sk, [9; 32], lag);
            let ds: Vec<Digest> = (0..48).map(digest).collect();
            for &d in &ds {
                w.append(d);
            }

            for n in 1..=48u64 {
                for a in 0..n {
                    for b in [a + 1, n] {
                        let p = w.prove(n, a, b);
                        let bytes = encode_range_proof(&p, b - a);
                        let expected = single_root::shape_lag(n, a, b, lag).framed();
                        assert_eq!(bytes.len() as u64, expected, "lag {lag} n {n} [{a},{b})");
                        let (q, len) = decode_range_proof(&bytes, lag).expect("decodes");
                        assert_eq!(len, b - a);
                        let digests = &ds[a as usize..b as usize];
                        single_root::verify(&w.vk(), &w.doc(), lag, &q, digests)
                            .expect("decoded proof verifies");
                    }
                }
            }
        }
    }
}
