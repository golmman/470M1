//! The pieces the pruned network shares with the file reader: a typed byte
//! reader, the dense layers' 1024-byte input and the changed-square mask.
//!
//! Provenance: fragments of provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/legacy.rs`
//! (`Reader`, `Transformed`, `changed_squares`; the AVX2 `list` kernel is
//! in `avx2/`); see `PROVENANCE.md`.

use std::fmt;

/// The first layer's values a side: 512 in the pruned network.
pub(super) const HALF: usize = 512;
/// The first layer's values both sides': 1024, as `Transformed` holds them.
pub(super) const INPUTS: usize = 1024;
/// The chunks of four outputs.
pub(super) const CHUNKS: usize = INPUTS / 4;

/// A file that ended before its header or weights did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Early;

impl fmt::Display for Early {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str("the network file ends early")
    }
}

/// A reader over a network file's bytes, each read a typed error rather than
/// a panic.
pub(super) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes }
    }

    /// Passes over `count` bytes.
    pub(super) fn skip(&mut self, count: usize) -> Result<(), Early> {
        self.bytes = self.bytes.get(count..).ok_or(Early)?;
        Ok(())
    }

    /// Whether every byte was read.
    pub(super) fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], Early> {
        let (head, rest) = self.bytes.split_first_chunk::<N>().ok_or(Early)?;
        self.bytes = rest;
        Ok(*head)
    }

    pub(super) fn u32(&mut self) -> Result<u32, Early> {
        self.take().map(u32::from_le_bytes)
    }

    pub(super) fn i32(&mut self) -> Result<i32, Early> {
        self.take().map(i32::from_le_bytes)
    }

    pub(super) fn i8(&mut self) -> Result<i8, Early> {
        self.take().map(i8::from_le_bytes)
    }

    /// The next `count` bytes, borrowed rather than copied.
    pub(super) fn bytes(&mut self, count: usize) -> Result<&'a [u8], Early> {
        let (head, rest) = self.bytes.split_at_checked(count).ok_or(Early)?;
        self.bytes = rest;
        Ok(head)
    }

    /// `count` values of `N` bytes each, read at once.
    pub(super) fn many<const N: usize, T>(
        &mut self,
        count: usize,
        read: fn([u8; N]) -> T,
    ) -> Result<Vec<T>, Early> {
        let (head, rest) = self.bytes.split_at_checked(count * N).ok_or(Early)?;
        self.bytes = rest;
        let (values, _) = head.as_chunks::<N>();
        Ok(values.iter().map(|&bytes| read(bytes)).collect())
    }
}

/// The first layer as the dense layers read it, with the chunks of four of
/// its outputs that are not all zero: most are, and the first dense layer and
/// the provability model read only the others. The chunks are listed in
/// order, those at even indices apart from those at odd ones, as the model
/// sums them apart.
#[repr(C, align(64))]
pub struct Transformed {
    pub values: [u8; INPUTS],
    chunks: [[u16; CHUNKS / 2]; 2],
    counts: [usize; 2],
}

impl Default for Transformed {
    fn default() -> Transformed {
        Transformed {
            values: [0; INPUTS],
            chunks: [[0; CHUNKS / 2]; 2],
            counts: [0; 2],
        }
    }
}

impl Transformed {
    /// The nonzero chunks at even indices and at odd ones, each in order.
    pub fn nonzero(&self) -> [&[u16]; 2] {
        [
            &self.chunks[0][..self.counts[0]],
            &self.chunks[1][..self.counts[1]],
        ]
    }

    /// Clips two halves of a first layer, the side to move's first, and lists
    /// the nonzero chunks. The pruned network writes its own outputs and only
    /// needs `list`; this keeps a simple reference for tests.
    #[cfg(test)]
    pub(crate) fn fill(&mut self, halves: [&[i16; HALF]; 2]) {
        for (half, values) in halves.into_iter().enumerate() {
            for (output, &value) in self.values[half * HALF..][..HALF].iter_mut().zip(values) {
                *output = value.clamp(0, 127) as u8;
            }
        }
        self.list();
    }

    /// Lists the nonzero chunks of `values`, for a network that writes them
    /// itself: eight chunks at a time, even and odd indices apart.
    pub(super) fn list(&mut self) {
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has AVX2.
            self.counts = unsafe { super::avx2::list(&self.values, &mut self.chunks) };
            return;
        }
        #[cfg(target_arch = "aarch64")]
        if std::arch::is_aarch64_feature_detected!("neon") {
            // SAFETY: the processor has NEON.
            self.counts = unsafe { super::neon::list(&self.values, &mut self.chunks) };
            return;
        }
        self.list_portable();
    }

    /// `list` one chunk at a time.
    pub(super) fn list_portable(&mut self) {
        self.counts = [0; 2];
        for (index, chunk) in self.values.as_chunks::<4>().0.iter().enumerate() {
            let parity = index % 2;
            self.chunks[parity][self.counts[parity]] = index as u16;
            self.counts[parity] += usize::from(u32::from_ne_bytes(*chunk) != 0);
        }
    }
}

/// The squares whose codes differ between two boards, a bit each. A code is
/// below 16, so a byte of two codes' difference plus 127 has its high bit set
/// if they differ and carries nothing into the next byte: no branch depends
/// on which squares changed.
pub(super) fn changed_squares(before: &[u8; 64], after: &[u8; 64]) -> u64 {
    let (before, _) = before.as_chunks::<8>();
    let (after, _) = after.as_chunks::<8>();
    let mut changed = 0;
    for (rank, (old, new)) in before.iter().zip(after).enumerate() {
        let differ = u64::from_le_bytes(*old) ^ u64::from_le_bytes(*new);
        let high = differ.wrapping_add(0x7f7f_7f7f_7f7f_7f7f) & 0x8080_8080_8080_8080;
        // The eight high bits, gathered into the top byte.
        let bits = (high >> 7).wrapping_mul(0x0102_0408_1020_4080) >> 56;
        changed |= bits << (8 * rank);
    }
    changed
}
