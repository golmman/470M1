//! The proof table's tests: one contract run for a table of its own and for
//! one threads share, plus a threaded stress test.

use super::{Proof, ProofSink, Proofs};
use crate::board::Move;
use std::sync::atomic::AtomicU32;

fn proof(length: u32, limit: u32) -> Proof {
    Proof {
        m: None,
        length,
        limit,
    }
}

impl Proofs {
    /// A table of `size` slots, for tests.
    fn sized(size: usize, shared: bool) -> Proofs {
        Proofs::with_entries(size, shared).expect("test table")
    }

    /// A table of `size` slots in stretches of `stretch`, for tests.
    fn sized_stretch(size: usize, stretch: usize, shared: bool) -> Proofs {
        let mut proofs = Proofs::sized(size, shared);
        proofs.stretch = stretch;
        if shared {
            proofs.versions = (0..size.div_ceil(stretch))
                .map(|_| AtomicU32::new(0))
                .collect();
        }
        proofs
    }
}

/// The table's contract, for a table of its own and for one threads share.
fn contract(f: impl Fn(Proofs)) {
    for shared in [false, true] {
        f(Proofs::new(1, shared).unwrap());
    }
}

#[test]
fn keeps_the_shortest_proof_for_each_counter() {
    contract(|proofs| {
        assert!(proofs.add(7, proof(5, 40)));
        assert!(proofs.add(7, proof(9, 80)));
        assert_eq!(proofs.get(7, 30).map(|p| p.length), Some(5));
        assert_eq!(proofs.get(7, 60).map(|p| p.length), Some(9));
        assert!(proofs.get(7, 90).is_none());
        // A proof as short that holds further replaces both.
        assert!(proofs.add(7, proof(5, 90)));
        assert_eq!(proofs.get(7, 85).map(|p| p.length), Some(5));
        assert_eq!(proofs.keys().filter(|&key| key == 7).count(), 1);
        // A longer one that holds less far adds nothing.
        assert!(proofs.add(7, proof(6, 50)));
        assert_eq!(proofs.keys().filter(|&key| key == 7).count(), 1);
        assert!(proofs.get(8, 0).is_none());
        assert_eq!(proofs.get(0, 1000).map(|p| p.limit), None);
        assert!(proofs.add(0, proof(0, u32::MAX)));
        assert_eq!(proofs.get(0, 1000).map(|p| p.limit), Some(u32::MAX));
    });
}

/// A proof comes back as it went in: every bit a move uses, lengths up to
/// 1,023 and limits up to 99 or any.
#[test]
fn keeps_proofs_whole() {
    contract(|proofs| {
        let whole = Proof {
            m: Some(Move::from_bits(0x0001)),
            length: 1023,
            limit: 0,
        };
        assert!(proofs.add(3, whole));
        assert_eq!(proofs.get(3, 0), Some(whole));
        let any = Proof {
            m: Some(Move::from_bits(0xddff)),
            length: 300,
            limit: u32::MAX,
        };
        assert!(proofs.add(5, any));
        assert_eq!(proofs.get(5, 1000), Some(any));
        assert!(proofs.add(5, proof(299, 99)));
        assert_eq!(proofs.get(5, 99), Some(proof(299, 99)));
    });
}

/// Positions whose keys start at the same slot all keep their proofs, and
/// the table refuses proofs past nine tenths full.
#[test]
fn fills_to_nine_tenths() {
    for shared in [false, true] {
        let proofs = Proofs::sized(64, shared);
        let size = proofs.entries.len();
        // Keys spread over the slots, and some that share them.
        let keys: Vec<u64> = (1..=size as u64)
            .map(|k| k.wrapping_mul(1 << 58) | k)
            .collect();
        let fit = size - (size / 10).max(1);
        for &key in &keys[..fit] {
            assert!(proofs.add(key, proof(2, 99)));
        }
        assert!(!proofs.add(keys[fit], proof(2, 99)));
        for &key in &keys[..fit] {
            assert!(proofs.get(key, 0).is_some(), "{key}");
        }
        assert!(proofs.get(keys[fit], 0).is_none());
    }
}

/// Dropping the mates in one, and the slots of replaced proofs, leaves every
/// other proof where a lookup finds it, in runs that share slots and cross
/// the end of the table, and frees their slots.
#[test]
fn drops_mates_and_keeps_the_rest() {
    for shared in [false, true] {
        let proofs = Proofs::sized(64, shared);
        // 64 slots: a key's top six bits are its place. Places near the end,
        // and at the start where the runs from the end go on.
        let places = [62, 63, 63, 61, 0, 63, 1, 62, 0, 2, 63, 60, 1, 3, 62, 63];
        let mut kept = Vec::new();
        let mut mates = Vec::new();
        for (i, &place) in places.iter().enumerate() {
            let key = (place << 58) | (i as u64 + 1);
            if i % 3 == 1 {
                let mate = Proof {
                    m: Some(Move::from_bits(0x0123)),
                    length: 1,
                    limit: 99,
                };
                assert!(proofs.add_mate(key, mate));
                assert_eq!(proofs.get(key, 99), Some(mate));
                mates.push(key);
            } else {
                assert!(proofs.add(key, proof(i as u32 + 2, 99)));
                kept.push(key);
            }
        }
        // Two proofs that one shorter one replaces, leaving a slot replaced.
        let key = (63 << 58) | 100;
        assert!(proofs.add(key, proof(5, 40)));
        assert!(proofs.add(key, proof(3, 20)));
        assert!(proofs.add(key, proof(2, 60)));
        kept.push(key);
        assert_eq!(proofs.taken(), places.len() + 2);
        assert_eq!(proofs.drop_mates(), mates.len());
        assert_eq!(proofs.taken(), kept.len());
        for &key in &kept {
            assert!(proofs.get(key, 0).is_some(), "{key:x}");
        }
        assert_eq!(proofs.get(key, 50).map(|p| p.length), Some(2));
        for &key in &mates {
            assert!(proofs.get(key, 0).is_none(), "{key:x}");
        }
        let mut keys: Vec<u64> = proofs.keys().collect();
        keys.sort_unstable();
        kept.sort_unstable();
        assert_eq!(keys, kept);
    }
}

/// A mate in one beats no other proof as short, and comes back as any other
/// proof does; dropping a position's proofs leaves the others'.
#[test]
fn keeps_mates_as_other_proofs() {
    for shared in [false, true] {
        let proofs = Proofs::sized(16, shared);
        let mate = Proof {
            m: Some(Move::from_bits(0x0456)),
            length: 1,
            limit: 99,
        };
        let other = Proof {
            m: Some(Move::from_bits(0x0789)),
            ..mate
        };
        assert!(proofs.add(3, other));
        assert!(proofs.add_mate(3, mate));
        assert_eq!(proofs.get(3, 99), Some(other));
        assert!(proofs.add_mate(4, mate));
        assert!(proofs.add(4, other));
        assert!(proofs.add(4, proof(3, 99)));
        assert_eq!(proofs.get(4, 99), Some(mate));
        assert!(proofs.add(5, proof(4, 99)));
        proofs.remove(4);
        assert!(proofs.get(4, 0).is_none());
        assert_eq!(proofs.get(3, 0), Some(other));
        assert_eq!(proofs.get(5, 0).map(|p| p.length), Some(4));
        assert_eq!(proofs.drop_mates(), 0);
        assert_eq!(proofs.taken(), 2);
    }
}

/// The move that marks key `p`'s proofs: its proof bits carry `p`.
fn marking(p: u64) -> Move {
    let p = (p / 4) as u16;
    Move::from_proof_bits(((p + 1) & 63) | (p << 6))
}

/// Threads adding, reading and removing at once read no proof but whole
/// ones: every proof found is one some thread stored for that position, and
/// the cyclic stretch locks never deadlock, even with as few stretches as
/// the keys' runs cross.
#[test]
fn threads_share_a_proof_table() {
    for stretches in [4, 1] {
        // 256 slots in `stretches` stretches, so runs cross and wrap them.
        let proofs = Proofs::sized_stretch(256, 256 / stretches, true);
        let proofs = &proofs;
        let (threads, each) = (4u64, 20_000u64);
        std::thread::scope(|scope| {
            for thread in 0..threads {
                scope.spawn(move || {
                    let mut x = 0x9e37_79b9_7f4a_7c15_u64 ^ thread;
                    for i in 0..each {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        // Few keys, so runs meet and wrap: the key's own
                        // length tells it.
                        let key = (x % 64) * 4 + 1;
                        let known = Proof {
                            m: Some(marking(key)),
                            length: (key / 4) as u32 * 8 + (i % 8) as u32 + 8,
                            limit: 80 + (i % 20) as u32,
                        };
                        proofs.add(key, known);
                        let other = (x >> 20) % 64 * 4 + 1;
                        if let Some(found) = proofs.get(other, 0) {
                            assert_eq!(found.length / 8 - 1, (other / 4) as u32);
                            assert_eq!(found.m, Some(marking(other)));
                        }
                        if i % 16 == 0 {
                            proofs.remove(x % 64 * 4 + 1);
                        }
                    }
                });
            }
        });
    }
}

struct Recording {
    accepted: std::sync::Mutex<Vec<(u64, Proof)>>,
}

impl Recording {
    fn new() -> Recording {
        Recording {
            accepted: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn facts(&self) -> Vec<(u64, Proof)> {
        self.accepted.lock().unwrap().clone()
    }
}

impl ProofSink for Recording {
    fn accept(&self, hash: u64, proof: Proof) {
        self.accepted.lock().unwrap().push((hash, proof));
    }
}

#[test]
fn the_sink_hears_only_facts_actually_written() {
    for shared in [false, true] {
        let proofs = Proofs::new(1, shared).unwrap();
        let sink = Recording::new();
        assert!(proofs.add_with_sink(7, proof(5, 40), &sink));
        assert_eq!(sink.facts(), vec![(7, proof(5, 40))]);
        assert!(proofs.add_with_sink(7, proof(6, 40), &sink));
        assert_eq!(sink.facts().len(), 1, "a dominated fact is not written");
        assert!(proofs.add_with_sink(7, proof(5, 90), &sink));
        assert_eq!(sink.facts(), vec![(7, proof(5, 40)), (7, proof(5, 90))]);
        assert!(proofs.add_with_sink(0, proof(5, 40), &sink));
        assert!(sink.facts().contains(&(0, proof(5, 40))));
        let mate = Proof {
            m: Some(Move::from_bits(0x0123)),
            length: 1,
            limit: 99,
        };
        assert!(proofs.add_mate_with_sink(0, mate, &sink));
        assert!(proofs.add_mate_with_sink(u64::MAX, mate, &sink));
        let facts = sink.facts();
        assert!(facts.contains(&(0, mate)));
        assert!(facts.contains(&(u64::MAX, mate)));
    }
}
