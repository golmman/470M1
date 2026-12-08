//! The table's memory pages: `prefetch`, the `Zeroed` bound and `Pages`, an
//! owned, fixed-length run backed on Linux by an anonymous mapping whose
//! pages are zero on first write and first asked to be huge.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/table.rs`); see
//! `PROVENANCE.md`.

use std::collections::TryReserveError;
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicU32, AtomicU64};

/// Asks the processor to start loading the cache line holding `item`, without
/// waiting for it: lookups of a position's children overlap their memory
/// latencies instead of paying each in turn, which matters once the tables
/// are larger than the caches and the filter no longer turns misses away.
pub fn prefetch<T>(item: &T) {
    let address = std::ptr::from_ref(item).cast::<u8>();
    #[cfg(target_arch = "aarch64")]
    // SAFETY: a prefetch is a hint that reads nothing and cannot fault.
    unsafe {
        std::arch::asm!(
            "prfm pldl1keep, [{address}]",
            address = in(reg) address,
            options(nostack, preserves_flags, readonly)
        );
    }
    #[cfg(target_arch = "x86_64")]
    // SAFETY: as above.
    unsafe {
        std::arch::x86_64::_mm_prefetch::<{ std::arch::x86_64::_MM_HINT_T0 }>(address.cast());
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    let _ = address;
}

mod zeroed {
    /// A type whose all-zero bit pattern is a valid value and its default.
    ///
    /// # Safety
    /// `T::default()` must equal the all-zero bit pattern, and every bit
    /// pattern of all zeros must be a valid `T`.
    pub(crate) unsafe trait Zeroed: Default {}
}

pub(crate) use zeroed::Zeroed;

// SAFETY: an atomic integer has its integer's bytes, and defaults to zero.
unsafe impl Zeroed for AtomicU64 {}
// SAFETY: an atomic integer has its integer's bytes, and defaults to zero.
unsafe impl Zeroed for AtomicU32 {}

/// An owned, fixed-length run of one of the search's large tables.
///
/// On Linux it is an anonymous `mmap`: the kernel supplies zeroed pages on
/// first write, so a table the search barely touches costs almost nothing up
/// front. Everywhere else, or if the mapping fails, it is an eager `Vec` of
/// default values, exactly the old path.
pub(crate) struct Pages<T> {
    storage: Storage<T>,
}

enum Storage<T> {
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    Mapped {
        pointer: NonNull<T>,
        length: usize,
    },
    Owned(Vec<T>),
}

impl<T: Zeroed> Pages<T> {
    fn new(count: usize) -> Result<Pages<T>, TryReserveError> {
        #[cfg(all(
            target_os = "linux",
            any(target_arch = "aarch64", target_arch = "x86_64")
        ))]
        if let Some(pages) = mapped(count) {
            return Ok(pages);
        }
        eager(count)
    }
}

impl<T> Deref for Pages<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match &self.storage {
            #[cfg(all(
                target_os = "linux",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            // SAFETY: the mapping is `length / size_of::<T>()` zeroed values,
            // valid because `T: Zeroed`.
            Storage::Mapped { pointer, length } => unsafe {
                std::slice::from_raw_parts(pointer.as_ptr(), length / size_of::<T>())
            },
            Storage::Owned(values) => values,
        }
    }
}

impl<T> DerefMut for Pages<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match &mut self.storage {
            #[cfg(all(
                target_os = "linux",
                any(target_arch = "aarch64", target_arch = "x86_64")
            ))]
            // SAFETY: as `deref`, and the owner is unique.
            Storage::Mapped { pointer, length } => unsafe {
                std::slice::from_raw_parts_mut(pointer.as_ptr(), *length / size_of::<T>())
            },
            Storage::Owned(values) => values,
        }
    }
}

#[cfg(all(
    target_os = "linux",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
unsafe extern "C" {
    fn munmap(address: *mut std::ffi::c_void, length: usize) -> i32;
}

impl<T> Drop for Pages<T> {
    fn drop(&mut self) {
        #[cfg(all(
            target_os = "linux",
            any(target_arch = "aarch64", target_arch = "x86_64")
        ))]
        if let Storage::Mapped { pointer, length } = &self.storage {
            // SAFETY: every element is a valid zeroed `T`, and the mapping
            // came from `mmap` with this length.
            unsafe {
                std::ptr::drop_in_place(std::ptr::slice_from_raw_parts_mut(
                    pointer.as_ptr(),
                    *length / size_of::<T>(),
                ));
                munmap(pointer.as_ptr().cast(), *length);
            }
        }
    }
}

// SAFETY: `Pages` uniquely owns its mapping (or vector), so moving it between
// threads moves the only handle.
unsafe impl<T: Send> Send for Pages<T> {}
// SAFETY: sharing `&Pages` only shares reads of the values, as `Vec` does.
unsafe impl<T: Sync> Sync for Pages<T> {}

/// `count` default values for one of the search's large tables, unless the
/// memory cannot be had, as a browser may refuse it. On Linux the pages come
/// from an anonymous mapping, so they are zero on first write, and are first
/// asked to be huge, as Stockfish asks for its hash: with small pages a table
/// of a gigabyte misses the processor's address translations on almost every
/// lookup, and Linux gives transparent huge pages by default only to memory
/// that asks for them. Where the kernel declines, the pages are the usual
/// ones. A failed mapping falls back to the eager path.
pub(crate) fn large<T: Zeroed>(count: usize) -> Result<Pages<T>, TryReserveError> {
    Pages::new(count)
}

/// The eager path: reserve and write every element, for a host whose kernel
/// cannot hand out zeroed pages lazily.
pub(crate) fn eager<T: Default>(count: usize) -> Result<Pages<T>, TryReserveError> {
    let mut values = Vec::<T>::new();
    values.try_reserve_exact(count)?;
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ))]
    advise_huge_pages(values.as_mut_ptr().cast(), count * size_of::<T>());
    values.resize_with(count, T::default);
    Ok(Pages {
        storage: Storage::Owned(values),
    })
}

/// A fresh anonymous mapping, zeroed by the kernel on first write, or nothing
/// if the kernel refuses it.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
fn mapped<T>(count: usize) -> Option<Pages<T>> {
    use std::ffi::{c_int, c_long, c_void};
    unsafe extern "C" {
        fn mmap(
            address: *mut c_void,
            length: usize,
            protection: c_int,
            flags: c_int,
            descriptor: c_int,
            offset: c_long,
        ) -> *mut c_void;
    }
    const PROT_READ: c_int = 0x1;
    const PROT_WRITE: c_int = 0x2;
    const MAP_PRIVATE: c_int = 0x2;
    const MAP_ANONYMOUS: c_int = 0x20;
    const MAP_NORESERVE: c_int = 0x4000;
    let length = count.checked_mul(size_of::<T>())?;
    if length == 0 {
        return None;
    }
    // SAFETY: an anonymous private mapping with no file, no fixed address and
    // no reserve; a failure returns `MAP_FAILED`, which is checked.
    let pointer = unsafe {
        mmap(
            std::ptr::null_mut(),
            length,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE,
            -1,
            0,
        )
    };
    if pointer.is_null() || pointer as usize == usize::MAX {
        return None;
    }
    debug_assert_eq!(pointer.addr() % align_of::<T>(), 0);
    advise_huge_pages(pointer.cast(), length);
    Some(Pages {
        // SAFETY: the kernel returned a page-aligned address, never null.
        storage: Storage::Mapped {
            pointer: unsafe { NonNull::new_unchecked(pointer.cast::<T>()) },
            length,
        },
    })
}

/// Asks Linux to back the whole huge pages inside these bytes with huge
/// pages, before anything is written to them.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "aarch64", target_arch = "x86_64")
))]
fn advise_huge_pages(start: *mut u8, length: usize) {
    use std::ffi::{c_int, c_void};
    unsafe extern "C" {
        fn madvise(address: *mut c_void, length: usize, advice: c_int) -> c_int;
    }
    /// Linux's value on x86-64 and aarch64.
    const MADV_HUGEPAGE: c_int = 14;
    const HUGE: usize = 2 << 20;
    let first = start.addr().next_multiple_of(HUGE);
    let end = (start.addr() + length) / HUGE * HUGE;
    if end > first {
        // SAFETY: the range lies inside the allocation, and the advice
        // changes how its pages are backed, never what they hold. A kernel
        // without transparent huge pages refuses it, which changes nothing.
        unsafe {
            madvise(
                start.wrapping_add(first - start.addr()).cast(),
                end - first,
                MADV_HUGEPAGE,
            )
        };
    }
}
