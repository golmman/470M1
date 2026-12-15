//! What is known about one child before searching it: settled explosions, mates,
//! repetitions and table hits, else its move's starting numbers.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the child
//! evaluation); see `PROVENANCE.md`.

use super::*;

impl<G: Guide, O: Observer, S: ProofSink> Dfpn<G, O, S> {
    /// What is known about a child before searching it, from its move's
    /// effect, with `remaining` attacker moves left there; the child position
    /// is built only for a check, a table lookup, or en passant.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn evaluate(
        &mut self,
        pos: &Position,
        mover: &Mover,
        m: Move,
        effect: &Effect,
        seen: bool,
        attacking: bool,
        remaining: u32,
        evasions: u32,
    ) -> Child {
        self.evals += 1;
        let counter = effect.counter;
        let hash = effect.hash;
        let key = self.key(hash, remaining);
        let history = if attacking {
            &self.attack_history
        } else {
            &self.defense_history
        };
        let score = history[history_index(pos, m)];
        let child = |value: Value, exploded: bool| Child {
            m,
            hash,
            counter,
            value,
            exploded,
            winning: false,
            score,
            simulated: false,
            fresh: false,
            group: false,
        };
        // Only a capture explodes a king, never the mover's.
        if mover.explodes_them(effect) {
            return if attacking {
                child(Value::WON, true)
            } else {
                child(Value::DRAWN, false)
            };
        }
        // A move after which the defender explodes the attacker's king at
        // once loses on any line.
        if attacking && mover.exposes(m, effect) {
            return child(Value::DRAWN, false);
        }
        if let Some(depth) = self.repeated(hash, counter) {
            let repeated = Value {
                cycle: depth,
                ..Value::DRAWN
            };
            return child(repeated, false);
        }
        // A defence after which the attacker explodes the defender's king at
        // once is won without a search, as a mate in one is, unless it
        // reaches the 50-move limit.
        if !attacking && counter <= LAST && mover.exposes(m, effect) {
            return Child {
                winning: true,
                ..child(Value::WON, false)
            };
        }
        // Most children are new: one bit of the filter says so for both tables.
        if seen && self.proof_within(hash, counter, remaining).is_some() {
            return child(Value::WON, false);
        }
        // Out of attacker moves, only a mate still wins.
        if remaining == 0 {
            let mated = mover.gives_check(m, effect)
                && self
                    .mated(&pos.play(m))
                    .is_some_and(|value| value.numbers.proof == 0);
            return child(if mated { Value::WON } else { Value::DRAWN }, false);
        }
        let check = mover.gives_check(m, effect);
        if counter > LAST {
            // Past the 50-move limit only a mate still counts.
            let value = match check.then(|| self.mated(&pos.play(m))).flatten() {
                Some(value) => self.settle(key, counter, value, 0),
                None => Value {
                    fifty: true,
                    ..Value::DRAWN
                },
            };
            return child(value, false);
        }
        // A mate in one the table notes is checked on the child's position,
        // made only then.
        let known = if seen {
            self.lookup(key, counter, |mate| self.mates_with(&pos.play(m), mate))
        } else {
            None
        };
        if let Some(value) = known
            && value.numbers.disproof == 0
        {
            return child(value, false);
        }
        if let Some(value) = known {
            return child(value, false);
        }
        // Met for the first time: settle mates and positions the attacker
        // cannot win, and otherwise start from how forcing the move was.
        let mut check_proof = 1;
        if check {
            let next = pos.play(m);
            if attacking {
                // A check is as hard to prove as it has evasions that
                // survive, and with none it wins in two moves; with no
                // evasion at all it mates.
                let (any, safe) = moves::replies(&next, evasions);
                if !any || safe == 0 && self.exposed(&next).is_some() {
                    return child(Value::WON, false);
                }
                check_proof = safe.max(1);
            } else if let Some(value) = self.mated(&next) {
                return child(self.settle(key, counter, value, 0), false);
            }
        }
        // Only a capture or a promotion changes the material.
        if (effect.capture || m.promotion().is_some())
            && mover.might_end_material(self.attacker, effect)
            && moves::cannot_win(&pos.play(m), self.attacker)
        {
            return child(self.settle(key, counter, Value::DRAWN, 0), false);
        }
        if !attacking {
            // A defence likely to refute is tried first: a check, a blast
            // that removes an attacking piece, or kings that can touch.
            let attackers = pos.by_color(self.attacker) & !pos.by_role(Role::Pawn);
            let good = check
                || (effect.capture && (attackers & !effect.occupied).any())
                || mover.connectable(m, effect);
            let disproof = if good { 1 } else { UNLIKELY };
            return Child {
                fresh: true,
                ..child(Value::open(Numbers { proof: 1, disproof }), false)
            };
        }
        let threats = if check { 0 } else { mover.threats(m, effect) };
        // So does a double threat no defence parries.
        if threats >= 2 && self.exposed(&pos.play(m)).is_some() {
            return child(Value::WON, false);
        }
        let proof = if check {
            check_proof
        } else {
            match threats {
                0 if mover.plain(m) && mover.blasted_cheaply(m, effect) => HANGING,
                0 => QUIET,
                1 if mover.blasted_cheaply(m, effect) => WEAK_THREAT,
                1 => THREAT,
                _ => 1,
            }
        };
        Child {
            fresh: true,
            ..child(Value::open(Numbers { proof, disproof: 1 }), false)
        }
    }
}
