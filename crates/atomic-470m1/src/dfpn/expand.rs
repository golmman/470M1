//! Scoring a position's moves into children: `children`, the one-move last
//! chance, and the delayed plain-move group.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the expansion); see
//! `PROVENANCE.md`.

use super::memory::GROUP;
use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// Scores a position's moves into `children`, with `remaining` attacker
    /// moves left; returns the step its evaluation scaled their starting
    /// numbers by, and whether the position is in check, which `mid` needs
    /// after the expansion and the mover already knows.
    pub(super) fn children(
        &mut self,
        pos: &Position,
        attacking: bool,
        remaining: u32,
        children: &mut Vec<Child>,
        depth: u32,
    ) -> (Option<f32>, bool) {
        let candidates = pos.pseudo_legal();
        let mover = Mover::new(pos);
        // The attacker's plain moves wait together.
        let group = attacking;
        let mut plain = 0;
        let left = remaining.saturating_sub(u32::from(attacking));
        if attacking && left == 0 {
            self.last_children(pos, &mover, children);
            return (None, mover.in_check());
        }
        // First every legal move's effect and its child's bit in the filter,
        // starting the table reads of the children it may hold: the reads do
        // not wait on one another, so their latencies overlap.
        let mut legal = std::mem::take(&mut self.scratch);
        legal.clear();
        let filtering = self.table().filtering();
        for &m in candidates.as_slice() {
            if group && mover.plain(m) {
                plain += u32::from(mover.legal(m));
                continue;
            }
            if mover.legal(m) {
                let effect = mover.effect(m);
                self.prefetch_child(effect.hash, left, filtering);
                legal.push((m, effect, !filtering));
            }
        }
        // Then the filter's bits, their loads under way, and the table reads
        // of the children it may hold.
        if filtering {
            self.read_filter(&mut legal, left);
        }
        children.clear();
        self.mark_repetitions(pos.halfmoves());
        for &(m, effect, seen) in &legal {
            children.push(self.evaluate(pos, &mover, m, &effect, seen, attacking, left, EVASIONS));
        }
        self.scratch = legal;
        if plain > 0 {
            let key = self.key(pos.hash(), remaining) ^ GROUP;
            let counter = pos.halfmoves();
            let known = self
                .lookup(key, counter, |_| false)
                .filter(|value| value.numbers.disproof != 0);
            children.push(Child {
                m: Move::default(),
                hash: key,
                counter,
                value: known.unwrap_or(Value::open(Numbers {
                    proof: QUIET,
                    disproof: plain,
                })),
                exploded: false,
                winning: false,
                score: 0,
                simulated: false,
                fresh: known.is_none(),
                group: true,
            });
        }
        let step = self
            .guide
            .step(pos, &mover, self.attacker, children, plain, depth);
        scale(children, attacking, step);
        (step, mover.in_check())
    }

    /// `children` for an attacker position with one move left, where only a
    /// move that wins at once counts: a plain move neither captures nor
    /// checks, so it cannot and is left out, and every other child is decided
    /// where it is scored, so nothing needs the position's evaluation. Apart
    /// from `children`, so that searches without a limit run the same code.
    #[inline(never)]
    fn last_children(&mut self, pos: &Position, mover: &Mover, children: &mut Vec<Child>) {
        let mut legal = std::mem::take(&mut self.scratch);
        legal.clear();
        let filtering = self.table().filtering();
        for &m in pos.pseudo_legal().as_slice() {
            if mover.plain(m) || !mover.legal(m) {
                continue;
            }
            let effect = mover.effect(m);
            self.prefetch_child(effect.hash, 0, filtering);
            legal.push((m, effect, !filtering));
        }
        if filtering {
            self.read_filter(&mut legal, 0);
        }
        children.clear();
        self.mark_repetitions(pos.halfmoves());
        for &(m, effect, seen) in &legal {
            children.push(self.evaluate(pos, mover, m, &effect, seen, true, 0, EVASIONS));
        }
        self.scratch = legal;
    }

    /// Scores the plain moves a group held, as `children` would have.
    pub(super) fn open_group(
        &mut self,
        pos: &Position,
        remaining: u32,
        children: &mut Vec<Child>,
        step: Option<f32>,
        depth: u32,
    ) {
        let first = children.len();
        let mover = Mover::new(pos);
        let left = remaining.saturating_sub(1);
        // The moves first, their filter words' loads started, as in `children`.
        let mut plain = std::mem::take(&mut self.scratch);
        plain.clear();
        let filtering = self.table().filtering();
        for &m in pos.pseudo_legal().as_slice() {
            if mover.plain(m) && mover.legal(m) {
                let effect = mover.effect(m);
                self.prefetch_child(effect.hash, left, filtering);
                plain.push((m, effect, !filtering));
            }
        }
        if filtering {
            self.read_filter(&mut plain, left);
        }
        self.mark_repetitions(pos.halfmoves());
        for &(m, effect, seen) in &plain {
            children.push(self.evaluate(pos, &mover, m, &effect, seen, true, left, EVASIONS));
        }
        self.scratch = plain;
        scale(&mut children[first..], true, step);
        self.guide.grade(pos, &mut children[first..], depth);
    }
}
