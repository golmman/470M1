//! The search's proof and disproof numbers: the values, the thresholds its
//! starting numbers come from, EF-PN's scaling and the 1+ε trick. Pure
//! arithmetic over `Child`; it knows nothing about the tables or the line.
//!
//! Provenance: adapted from provari `v0.1.0` (`src/dfpn.rs`, the numbers and
//! ordering part); see `PROVENANCE.md`.

use crate::board::Move;

pub(super) const INFINITY: u32 = 1 << 30;
/// The starting proof numbers of attacker moves: a check or a threat to
/// explode the king two ways starts at 1, one threat at `THREAT`, and a quiet
/// move at `QUIET`.
pub(super) const THREAT: u32 = 4;
pub(super) const QUIET: u32 = 9;
/// A plain move whose piece the defender can blow up without losing
/// material, after Stockfish's ordering, which ranks a quiet move lower when
/// a cheaper piece attacks where it lands.
pub(super) const HANGING: u32 = 15;
/// A threat from a piece the defender can blow up without losing material.
pub(super) const WEAK_THREAT: u32 = 8;
/// A check starts at its number of evasions that do not lose at once, up to
/// this many.
pub(super) const EVASIONS: u32 = 8;
/// A defence unlikely to refute starts at this disproof number, so that
/// likelier ones are tried first.
pub(super) const UNLIKELY: u32 = 2;
/// The depth of a refutation's repetition when it relies on none.
pub(super) const ANY_LINE: u32 = u32::MAX;

/// EF-PN's parameters: how much a parent's evaluation weighs on its new
/// children's starting numbers. `EF_A`, like the other constants here, is
/// provari's; `EF_B` was fitted to our tree by the `tune` initiative
/// (provari's is 5).
const EF_A: u32 = 10;
const EF_B: u32 = 8;
/// How steeply a model's chance scales the starting numbers: by 10^MAGNITUDE
/// for each unit of its logit, down for proof numbers and up for disproof
/// numbers.
const MAGNITUDE: f32 = 0.25;
/// The evaluation that decides a position for the network: five pawns in
/// Atomic-Stockfish's 208-to-a-pawn units.
pub(super) const DECISIVE: i32 = 5 * 208;
/// A quiet move's starting number when the provability model was fitted,
/// which its feature of the cheapest child's number keeps as its scale.
pub(super) const FITTED_QUIET: f32 = 16.0;

#[derive(Clone, Copy)]
pub(super) struct Numbers {
    pub(super) proof: u32,
    pub(super) disproof: u32,
}

const WON: Numbers = Numbers {
    proof: 0,
    disproof: INFINITY,
};
pub(super) const LOST: Numbers = Numbers {
    proof: INFINITY,
    disproof: 0,
};

/// What the search knows about a position on the current line.
#[derive(Clone, Copy)]
pub(super) struct Value {
    pub(super) numbers: Numbers,
    /// For a refutation: the depth on the line of the earliest repeated
    /// position it relies on, or `ANY_LINE`.
    pub(super) cycle: u32,
    /// For a refutation: whether it relies on the 50-move limit.
    pub(super) fifty: bool,
}

impl Value {
    pub(super) const WON: Value = Value::open(WON);
    pub(super) const DRAWN: Value = Value::open(LOST);

    pub(super) const fn open(numbers: Numbers) -> Value {
        Value {
            numbers,
            cycle: ANY_LINE,
            fifty: false,
        }
    }
}

/// One scored move into a position, or the delayed group of the attacker's
/// plain moves.
pub struct Child {
    pub(super) m: Move,
    pub(super) hash: u64,
    pub(super) counter: u32,
    pub(super) value: Value,
    /// The move exploded the defender's king.
    pub(super) exploded: bool,
    /// A defence after which the attacker explodes the king at once.
    pub(super) winning: bool,
    /// How often the move proved a position, attacking, or refuted one,
    /// defending: the history heuristic, which breaks ties.
    pub(super) score: u32,
    /// A defence a sibling's proof has been replayed on.
    pub(super) simulated: bool,
    /// Starting numbers, which the parent's evaluation scales, rather than
    /// known ones.
    pub(super) fresh: bool,
    /// Not a move: the attacker's plain moves together, scored only when the
    /// search first wants one of them.
    pub(super) group: bool,
}

/// `x.round()`. WebAssembly has no instruction for it and calls a library
/// function, slowly; there, `round_by_truncation`.
#[cfg(target_arch = "wasm32")]
fn round(x: f32) -> f32 {
    round_by_truncation(x)
}

#[cfg(not(target_arch = "wasm32"))]
fn round(x: f32) -> f32 {
    x.round()
}

/// Scales the new children's starting numbers by their parent's evaluation,
/// as EF-PN does (Winands and Schadd): `attacking` when the parent is the
/// attacker's, `step` from 0 (the defender clearly ahead) to 2.
pub(super) fn scale(children: &mut [Child], attacking: bool, step: Option<f32>) {
    let Some(step) = step else {
        return;
    };
    let (a, b) = (EF_A as f32, EF_B as f32);
    let times = |number: u32, factor: f32| (round(number as f32 * factor) as u32).min(1 << 24);
    // A model's step scales both numbers, uncapped and alike: proof numbers
    // grow by 10^(-MAGNITUDE logit) and disproof numbers by
    // 10^(MAGNITUDE logit) from EF-PN's at an average position. Steps 0 and 2
    // keep EF-PN's formula, bit for bit, as the hand guide uses it.
    let logit = (step > 0.0 && step < 2.0).then(|| (step / (2.0 - step)).ln());
    let effort = logit.map(|logit| exp10(-MAGNITUDE * logit));
    let refute = logit.map(|logit| exp10(MAGNITUDE * logit));
    for child in children.iter_mut().filter(|child| child.fresh) {
        let numbers = &mut child.value.numbers;
        if attacking {
            numbers.proof = match effort {
                Some(effort) => times(numbers.proof, ((1.0 + b) * effort).max(1.0)),
                None => times(numbers.proof, 1.0 + b * (2.0 - step)),
            };
            numbers.disproof = match refute {
                Some(refute) => times(numbers.disproof, ((1.0 + a) * refute).max(1.0)),
                None => times(numbers.disproof, 1.0 + a * step),
            };
        } else {
            // A defence's new children start at proof number 1.
            numbers.proof = match effort {
                Some(effort) => times(numbers.proof, ((1.0 + a) * effort).max(1.0)),
                None => times(numbers.proof, 1.0) + round(a * (2.0 - step)) as u32,
            };
            numbers.disproof = match refute {
                Some(refute) => times(numbers.disproof, ((1.0 + b) * refute).max(1.0)),
                None => times(numbers.disproof, 1.0 + b * step),
            };
        }
    }
}

/// 10^x, for a model's step.
fn exp10(x: f32) -> f32 {
    10f32.powf(x)
}

/// A model's step, between 0 and 2, with its odds, step / (2 - step), moved
/// by `unit` percent: computed in f64 and kept off the endpoints, which
/// `scale` treats apart.
pub(super) fn perturb_model_step(step: f32, unit: f32) -> f32 {
    debug_assert!((0.0..=2.0).contains(&step));
    debug_assert!((-1.0..=1.0).contains(&unit));
    if step == 0.0 || step == 2.0 {
        return step;
    }
    let multiplier = 1.0 + 0.01 * f64::from(unit);
    let value = f64::from(step);
    let perturbed = (2.0 * value * multiplier / (2.0 - value + value * multiplier)) as f32;
    perturbed.clamp(f32::from_bits(1), f32::from_bits(2.0f32.to_bits() - 1))
}

/// How a seed breaks an otherwise exact tie: lower wins, and 0 is no seed,
/// which leaves the first child the best.
fn tie(hash: u64, seed: u64) -> u64 {
    if seed == 0 {
        0
    } else {
        hash.wrapping_add(seed).wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

/// Combines the children: the position's value, the child to search, and the
/// second-best child's deciding number, each child's deciding number as
/// `seen` sees it from its own (`crowded`); the other numbers are summed as
/// they are.
pub(super) fn combine(
    children: &[Child],
    attacking: bool,
    seed: u64,
    mut seen: impl FnMut(&Child, u32) -> u32,
) -> (Value, usize, u32) {
    let mut best_score = 0;
    let mut best_tie = 0;
    let mut best = 0;
    let mut first = u32::MAX;
    let mut second = u32::MAX;
    let mut sum = 0u32;
    // With every child refuted, a refutation relies on what any of them does.
    let mut cycle = ANY_LINE;
    let mut fifty = false;
    // With one refuted, it relies only on what the sturdiest one does.
    let mut sturdiest: Option<(u32, bool)> = None;
    for (index, child) in children.iter().enumerate() {
        let numbers = child.value.numbers;
        // Attacking, a child is best when cheapest to prove; defending, when
        // cheapest to refute.
        let (deciding, summed) = if attacking {
            (numbers.proof, numbers.disproof)
        } else {
            (numbers.disproof, numbers.proof)
        };
        sum = sum.saturating_add(summed);
        // A child seen no cheaper than it is, already dearer than the second
        // best, can be neither: it needs no look.
        let deciding = if deciding > second {
            deciding
        } else {
            seen(child, deciding)
        };
        // Ties go to the move with more history, then to the seed's pick.
        let child_tie = tie(child.hash, seed);
        if deciding < first
            || (deciding == first
                && (child.score > best_score
                    || (child.score == best_score && child_tie < best_tie)))
        {
            second = first;
            first = deciding;
            best = index;
            best_score = child.score;
            best_tie = child_tie;
        } else if deciding < second {
            second = deciding;
        }
        if numbers.disproof == 0 {
            cycle = cycle.min(child.value.cycle);
            fifty |= child.value.fifty;
            let sturdiness = (child.value.cycle, !child.value.fifty);
            if sturdiest.is_none_or(|known| sturdiness > known) {
                sturdiest = Some(sturdiness);
            }
        }
    }
    let (first, second) = (first.min(INFINITY), second.min(INFINITY));
    // Only a settled child makes a sum infinite: sums over many open ones
    // grow fast, and one that reached infinity would read as settled.
    let sum = if sum >= INFINITY
        && !children.iter().any(|child| {
            let numbers = child.value.numbers;
            (if attacking {
                numbers.disproof
            } else {
                numbers.proof
            }) >= INFINITY
        }) {
        INFINITY - 1
    } else {
        sum.min(INFINITY)
    };
    let numbers = if attacking {
        Numbers {
            proof: first,
            disproof: sum,
        }
    } else {
        Numbers {
            proof: sum,
            disproof: first,
        }
    };
    let value = if numbers.disproof != 0 {
        Value::open(numbers)
    } else if attacking {
        Value {
            numbers,
            cycle,
            fifty,
        }
    } else {
        let (cycle, sturdy) = sturdiest.unwrap_or((ANY_LINE, true));
        Value {
            numbers,
            cycle,
            fifty: !sturdy,
        }
    };
    (value, best, second)
}

/// A child's limit on the number its parent sums: its own number plus what
/// the sum may still grow by. A parent without a limit gives none: its sum may
/// stand just below infinity (see `combine`), and taking that from infinity
/// would leave the child a margin of one, sending it back after every step.
pub(super) fn share(limit: u32, sum: u32, own: u32) -> u32 {
    if limit >= INFINITY {
        INFINITY
    } else {
        capped(limit - sum + own)
    }
}

fn capped(value: u32) -> u32 {
    value.min(INFINITY)
}

/// The 1+ε trick, ε = 1/8: a child may run until it is somewhat worse than
/// the second-best one, which spares many switches between near-equal
/// children.
pub(super) fn widen(second: u32) -> u32 {
    if second >= INFINITY {
        INFINITY
    } else {
        capped(second + 1 + second / 8)
    }
}

/// A deciding number grown by `SPREAD` percent for
/// each of `busy` threads searching below its position, as Kaneko's virtual
/// numbers count them (2010), and kept below infinity, which would read as
/// settled. A settled position's stays as it is.
pub(super) fn crowd(deciding: u32, busy: u16) -> u32 {
    if busy == 0 || deciding == 0 || deciding >= INFINITY {
        return deciding;
    }
    let each = (u64::from(deciding) * super::together::SPREAD)
        .div_ceil(100)
        .max(1);
    let crowded = u64::from(deciding) + each * u64::from(busy);
    crowded.min(u64::from(INFINITY - 1)) as u32
}

/// A position's slot among the threads' marks (`Store::busy`).
pub(super) fn busy_slot(hash: u64) -> usize {
    (hash >> (64 - super::together::BUSY_BITS)) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ef_b_weighs_a_fresh_attacker_proof_number_at_an_even_step() {
        let mut children = [Child {
            m: Move::default(),
            hash: 0,
            counter: 0,
            value: Value::open(Numbers {
                proof: 4,
                disproof: 3,
            }),
            exploded: false,
            winning: false,
            score: 0,
            simulated: false,
            fresh: true,
            group: false,
        }];
        scale(&mut children, true, Some(1.0));
        assert_eq!(children[0].value.numbers.proof, 4 * (1 + EF_B));
    }
}
