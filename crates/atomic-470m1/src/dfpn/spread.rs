//! Spread: together-only reads of the shared store inside the descent —
//! the 16-node re-read of open children (`refresh`) and Kaneko's virtual
//! numbers (`crowded`), which grow a child's deciding number for each other
//! thread searching below it.
//!
//! Provenance: adapted from provari `v0.5.0` (`src/dfpn.rs`'s `refresh` and
//! `crowded`); see `PROVENANCE.md`.

use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Together: what the store now knows of the open children, as `mid`
    /// would find it on reaching each.
    pub(super) fn refresh(&self, pos: &Position, children: &mut [Child]) {
        let remaining = self.remaining(self.path.len());
        let filtering = self.table().filtering();
        let open =
            |child: &Child| child.value.numbers.proof != 0 && child.value.numbers.disproof != 0;
        let moves = |child: &&Child| open(child) && !child.group;
        // The reads started first, as `children` starts them: the filter's
        // words, then the entries of the children it may hold.
        for child in children.iter().filter(moves) {
            self.prefetch_child(child.hash, remaining, filtering);
        }
        if filtering {
            for child in children.iter().filter(moves) {
                let key = self.key(child.hash, remaining);
                if self.seen(child.hash, key) {
                    self.table().prefetch(key);
                    self.proofs().prefetch(child.hash);
                }
            }
        }
        for child in children.iter_mut().filter(|child| open(child)) {
            let known = if child.group {
                self.lookup(child.hash, child.counter, |_| false)
                    .filter(|value| value.numbers.disproof != 0)
            } else if self
                .proof_within(child.hash, child.counter, remaining)
                .is_some()
            {
                Some(Value::WON)
            } else {
                let key = self.key(child.hash, remaining);
                self.lookup(key, child.counter, |mate| {
                    self.mates_with(&pos.play(child.m), mate)
                })
            };
            if let Some(value) = known {
                child.value = value;
                child.fresh = false;
            }
        }
    }

    /// A child's deciding number grown for each other thread searching
    /// below it (`crowd`); the plain-move group is never searched below.
    pub(super) fn crowded(&self, child: &Child, deciding: u32) -> u32 {
        if child.group {
            return deciding;
        }
        let busy = self.store.busy[busy_slot(child.hash)].load(Relaxed);
        crowd(deciding, busy)
    }
}
