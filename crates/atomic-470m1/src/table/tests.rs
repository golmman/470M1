//! The table's tests: one contract run for a table of its own and for one
//! threads share, plus a threaded stress test.

use super::{Known, Table, large};
use std::sync::atomic::{AtomicUsize, Ordering};

static DROPS: AtomicUsize = AtomicUsize::new(0);

/// A value that counts its drops, so the test sees every element go.
#[derive(Default)]
struct Counted(u64);

impl Drop for Counted {
    fn drop(&mut self) {
        DROPS.fetch_add(1, Ordering::Relaxed);
    }
}

// SAFETY: `Counted`'s only field is a `u64` whose default is zero.
unsafe impl super::Zeroed for Counted {}

/// The eager fallback also hands out zeroed elements and drops them.
#[test]
fn the_eager_fallback_is_zeroed_and_drops() {
    DROPS.store(0, Ordering::Relaxed);
    {
        let values = super::pages::eager::<Counted>(16).expect("eager allocation");
        assert_eq!(values.len(), 16);
        assert!(values.iter().all(|value| value.0 == 0));
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), 16);
}

/// `large` hands out zeroed elements and drops every one of them.
#[test]
fn large_allocates_zeroed_values_that_drop() {
    DROPS.store(0, Ordering::Relaxed);
    {
        let values = large::<Counted>(1024).expect("zeroed allocation");
        assert_eq!(values.len(), 1024);
        assert!(values.iter().all(|value| value.0 == 0));
        assert_eq!(DROPS.load(Ordering::Relaxed), 0);
    }
    assert_eq!(DROPS.load(Ordering::Relaxed), 1024);
}

/// A hash whose check bits, and so whose filter bit, are `check`.
fn hash(check: u64) -> u64 {
    check << 32 | 0x5bd1
}

/// The `i`th of hashes whose filter bits are spread as positions' are, each
/// of the first 2^19 a bit of its own in a filter of 2^20, never 2^19's.
fn spread(i: u64) -> u64 {
    hash(u64::from((i as u32).wrapping_mul(0x9e37_79b9)))
}

/// The table's contract, for a table of its own and for one threads share:
/// `f` asserts it on a fresh table.
fn contract(shared: bool, f: impl Fn(&Table)) {
    f(&Table::new(1, shared).unwrap());
}

/// The filter turns away positions while it is sparse, and is dropped once
/// a quarter of its bits are set — shared, once a sample says so, by
/// `drop_filter`; held positions are found either way.
#[test]
fn drops_a_filled_filter() {
    for shared in [false, true] {
        contract(shared, |table| {
            // One megabyte: 16,384 clusters, so the filter's least 2^20 bits.
            let held = hash(3);
            table.put(
                held,
                Known::Open {
                    proof: 2,
                    disproof: 7,
                },
                1,
            );
            let absent = hash(1 << 19);
            assert!(table.filtering() && table.may_hold(held) && !table.may_hold(absent));
            // With the held position's, a quarter of the 2^20 bits.
            for check in 4..(1 << 18) + 3 {
                table.note(hash(check));
            }
            if shared {
                // Shared, nothing drops in `note`; the filter is not yet
                // dense at under a quarter, and is once a third is set.
                for i in 0..(1 << 20) / 3 - (1 << 18) {
                    table.note(spread(i));
                }
                assert!(table.filtering() && table.filter_is_dense());
                table.drop_filter();
            } else {
                assert!(table.filtering() && !table.may_hold(absent));
                // One bit more drops it.
                table.note(hash((1 << 18) + 3));
            }
            assert!(!table.filtering() && table.may_hold(absent));
            assert!(matches!(
                table.get(held),
                Some(Known::Open {
                    proof: 2,
                    disproof: 7
                })
            ));
            assert!(table.get(absent).is_none());
        });
    }
}

/// A table of any size spreads positions over its clusters evenly, by the
/// low half of their hash, and tells apart those in one cluster by the high
/// half; at a power of two, the lowest bits pick the cluster.
#[test]
fn takes_any_size() {
    for shared in [false, true] {
        // Three megabytes: 49,152 clusters, not a power of two.
        let table = Table::new(3, shared).unwrap();
        let clusters = table.clusters.len();
        assert_eq!(clusters, 49_152);
        let mut held = vec![0; clusters];
        for i in 0..clusters as u64 * 4 {
            let low = (2 * i + 1) * (1 << 31) / (clusters as u64 * 4);
            held[table.index(i << 32 | low)] += 1;
        }
        assert!(held.iter().all(|&positions| positions == 4));
        let last = |check: u64| check << 32 | 0xffff_ffff;
        assert_eq!(table.index(last(1)), clusters - 1);
        for check in 1..=4 {
            let proof = check as u32;
            table.put(last(check), Known::Open { proof, disproof: 1 }, 1);
        }
        for check in 1..=4 {
            let known = table.get(last(check));
            assert!(matches!(known, Some(Known::Open { proof, .. }) if u64::from(proof) == check));
        }
        assert!(table.get(last(5)).is_none());
        // One megabyte: 16,384 clusters, which the lowest 14 bits pick.
        let table = Table::new(1, shared).unwrap();
        let mut hash = 0x1234_5678_9abc_def0_u64;
        for _ in 0..10_000 {
            assert_eq!(table.index(hash), hash as usize & 0x3fff);
            hash = hash.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(1);
        }
    }
}

/// A 144 MB table, not a power of two, allocates and indexes by a multiply
/// and a shift rather than a mask.
#[test]
fn a_144_megabyte_table_allocates_by_multiply_shift() {
    let table = Table::new(144, false).expect("144 MB");
    assert_eq!(table.clusters.len(), 144 << 20 >> 6);
    assert_eq!(table.turn, 0);
    for i in 0..8 {
        let held = 0x0123_4567_89ab_cdef_u64.wrapping_add(i);
        table.put(
            held,
            Known::Open {
                proof: 2,
                disproof: 3,
            },
            1,
        );
        assert!(table.get(held).is_some());
    }
    assert_eq!(table.index(0), 0);
    assert_eq!(table.index(u64::from(u32::MAX)), table.clusters.len() - 1);
}

/// A dropped filter is rebuilt and read again when the positions held would
/// set at most a quarter of its bits, and stays dropped otherwise.
#[test]
fn a_rebuild_takes_back_a_sparse_filter() {
    for shared in [false, true] {
        contract(shared, |table| {
            let held = hash(3);
            table.put(
                held,
                Known::Open {
                    proof: 2,
                    disproof: 7,
                },
                1,
            );
            for check in 4..(1 << 18) + 4 {
                table.note(hash(check));
            }
            if shared {
                for i in 0..(1 << 20) / 3 {
                    table.note(spread(i));
                }
                table.drop_filter();
            }
            assert!(!table.filtering());
            // Held elsewhere: too many for a quarter of the bits.
            let many = 0.3 * f64::from(1 << 20);
            table.rebuild_filter(std::iter::empty(), many as usize);
            assert!(!table.filtering());
            // Few: the filter holds the table's position and the one
            // elsewhere.
            let elsewhere = hash(5);
            table.rebuild_filter(std::iter::once(elsewhere), 1);
            assert!(table.filtering() && table.may_hold(held) && table.may_hold(elsewhere));
            assert!(!table.may_hold(hash(1 << 19)) && !table.may_hold(hash(4)));
        });
    }
}

/// Shared, an entry read half from one write and half from another is a
/// miss, its kept check bits no longer the position's.
#[test]
fn a_torn_shared_entry_reads_as_a_miss() {
    contract(true, |table| {
        let open = hash(7);
        table.put(
            open,
            Known::Open {
                proof: 5,
                disproof: 11,
            },
            300,
        );
        assert!(matches!(
            table.get(open),
            Some(Known::Open {
                proof: 5,
                disproof: 11
            })
        ));
        let slot = table
            .cluster(open)
            .slots
            .iter()
            .find(|slot| table.check_of(slot) == 7)
            .unwrap();
        let tail = slot.tail.load(Ordering::Relaxed);
        slot.tail.store(tail ^ (1 << 33), Ordering::Relaxed);
        assert!(table.get(open).is_none());
    });
}

/// Threads storing and reading at once lose no filter bit and read no entry
/// but whole ones: every entry found is one some thread stored for that
/// position.
#[test]
fn threads_share_a_table() {
    let table = Table::new(1, true).unwrap();
    let (threads, each) = (4u64, 20_000u64);
    // A few positions, so that threads meet in their slots, with check bits
    // spread as a hash's are; each entry's numbers tell its position.
    let position = |p: u64| u64::from(((2 * p + 1) as u32).wrapping_mul(0x9e37_79b9)) << 32;
    std::thread::scope(|scope| {
        for thread in 0..threads {
            let table = &table;
            scope.spawn(move || {
                let mut x = 0x9e37_79b9_7f4a_7c15_u64 ^ thread;
                for i in 0..each * 4 {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    let p = x % 64;
                    let proof = (p as u32 + 1) * 4 + (i % 4) as u32;
                    let entry = Known::Open {
                        proof,
                        disproof: proof,
                    };
                    table.put(position(p) | x >> 52, entry, i);
                    if i % 4 == 0 {
                        table.note(hash(4096 + thread * each + i / 4));
                    }
                    let p = (x >> 20) % 64;
                    if let Some(known) = table.get(position(p) | x >> 52) {
                        let Known::Open { proof, disproof } = known else {
                            panic!("only open entries were stored");
                        };
                        assert_eq!((proof, u64::from(proof / 4 - 1)), (disproof, p));
                    }
                }
            });
        }
    });
    // Under a quarter of the filter's bits: it is still read, and holds
    // every noted position.
    assert!(table.filtering() && !table.filter_is_dense());
    for position in 4096..4096 + threads * each {
        assert!(table.may_hold(hash(position)));
    }
}
