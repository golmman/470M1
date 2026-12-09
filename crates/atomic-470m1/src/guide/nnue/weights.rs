//! The two weight tables' mixed storage: read in place from the binary's
//! bytes, then copied once into owned memory when a search runs long.

use std::borrow::Cow;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;

use super::stacks::Network;

/// A weight table read in place until `settle` replaces the reads with a
/// copy on owned memory (which the allocator puts on huge pages).
pub(super) struct Weights {
    /// Where reads come from until the copy is in place.
    read: Cow<'static, [i8]>,
    /// The owned copy `settle` publishes to every later read.
    copy: OnceLock<Box<[i8]>>,
}

impl Weights {
    /// A table still read in place: `get` borrows `read` until `settle` runs.
    pub(super) fn new(read: Cow<'static, [i8]>) -> Weights {
        Weights {
            read,
            copy: OnceLock::new(),
        }
    }

    /// The copy when `settle` made one, else the table read in place.
    #[inline]
    pub(super) fn get(&self) -> &[i8] {
        match self.copy.get() {
            Some(copy) => copy,
            None => &self.read,
        }
    }

    /// Copies a borrowed table once into owned memory, so later reads stop
    /// touching the binary's small pages; an owned table (a named
    /// `--network`) is left as it is, and a refused allocation leaves the
    /// table borrowed, the same bytes either way.
    pub(super) fn settle(&self) {
        let Cow::Borrowed(slice) = &self.read else {
            return;
        };
        let mut copy = Vec::new();
        if copy.try_reserve_exact(slice.len()).is_err() {
            return;
        }
        copy.extend_from_slice(slice);
        let _ = self.copy.set(copy.into_boxed_slice());
    }

    /// Whether `settle`'s copy is in place.
    #[cfg(test)]
    pub(super) fn copied(&self) -> bool {
        self.copy.get().is_some()
    }
}

impl Network {
    /// Copies the two weight tables once for a search that runs long. Every
    /// later caller returns at once, whatever state the copies are in.
    pub(crate) fn copy_tables(&self) {
        if self.copying.swap(true, Ordering::Relaxed) {
            return;
        }
        self.threats.settle();
        self.piece_squares.settle();
    }

    /// Whether both tables read from their owned copies.
    #[cfg(test)]
    pub(crate) fn tables_copied(&self) -> bool {
        self.threats.copied() && self.piece_squares.copied()
    }
}
