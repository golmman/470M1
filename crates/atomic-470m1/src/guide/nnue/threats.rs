//! The pruned network's threat and pawn-pair inputs.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/nnue/sfnnv20.rs`
//! (`reach`, `ThreatTables`, `PAIRED`, `squares`, `threat`, `pairs`;
//! `atomic-movegen` attacks); see `PROVENANCE.md`.

use std::sync::LazyLock;

use crate::types::{Bitboard, Color, Square, attacks};

use super::inputs::{BISHOP, KING, KNIGHT, PAIRS, PAWN, QUEEN, ROOK, THREATS, WHITE};

/// A piece's attacks on an empty board, a pawn's by its color.
fn reach(role: usize, white: bool, square: usize) -> u64 {
    let square = Square::from_u8(square as u8);
    let color = if white { Color::White } else { Color::Black };
    match role {
        PAWN => attacks::pawn_attacks(color, square).0,
        KNIGHT => attacks::knight_attacks(square).0,
        BISHOP => attacks::bishop_attacks(square, Bitboard(0)).0,
        ROOK => attacks::rook_attacks(square, Bitboard(0)).0,
        QUEEN => attacks::queen_attacks(square, Bitboard(0)).0,
        _ => attacks::king_attacks(square).0,
    }
}

/// A threat's input is the sum of two numbers these tables hold.
struct ThreatTables {
    /// By the attacker's code times 16 plus the attacked piece's, as White
    /// sees them, and by whether the attacker's square is below the attacked
    /// one's: where the pair's inputs start, or THREATS and beyond for a
    /// pair without inputs. Pieces of one type attack each other alike, so
    /// only the attack from the higher square has an input.
    pairs: [[u32; 2]; 256],
    /// By the attacker's role and both squares, oriented: how many attacks
    /// its role makes from the squares before its own, then from its own on
    /// the squares below the attacked one. A pawn's attacks are Black's
    /// where the attacked square is below its own, else White's.
    squares: [[[u16; 64]; 64]; 7],
}

static THREAT_TABLES: LazyLock<ThreatTables> = LazyLock::new(|| {
    // The place of each attacked role among an attacker's targets, or -1
    // where there is no input: a pawn's are knights and rooks (pawn pairs
    // have their own inputs), and no piece's are kings.
    const TARGETS: [[i32; 6]; 6] = [
        [-1, 0, -1, 1, -1, -1],
        [0, 1, 2, 3, 4, -1],
        [0, 1, 2, 3, -1, -1],
        [0, 1, 2, 3, -1, -1],
        [0, 1, 2, 3, 4, -1],
        [-1, -1, -1, -1, -1, -1],
    ];
    const TARGET_COUNTS: [i32; 7] = [0, 4, 10, 8, 8, 10, 0];
    let mut tables = ThreatTables {
        pairs: [[THREATS as u32; 2]; 256],
        squares: [[[0; 64]; 64]; 7],
    };
    let mut attacks_of = [0i32; 7];
    let mut role = PAWN;
    while role <= KING {
        let mut offset = 0u32;
        let mut from = 0;
        while from < 64 {
            let mut to = 0;
            while to < 64 {
                let reached = reach(role, to >= from, from);
                tables.squares[role][from][to] =
                    (offset + (((1u64 << to) - 1) & reached).count_ones()) as u16;
                to += 1;
            }
            if role != PAWN || (8..56).contains(&from) {
                offset += reach(role, true, from).count_ones();
            }
            from += 1;
        }
        attacks_of[role] = offset as i32;
        role += 1;
    }
    let mut start = 0i32;
    // White's pieces by role, then Black's, as the engine numbers them.
    let mut attacker = 0;
    while attacker < 12 {
        let (attacker_white, attacker_role) = (attacker < 6, attacker % 6 + 1);
        let count = TARGET_COUNTS[attacker_role];
        let mut attacked = 0;
        while attacked < 12 {
            let (attacked_white, attacked_role) = (attacked < 6, attacked % 6 + 1);
            let place = TARGETS[attacker_role - 1][attacked_role - 1];
            if place >= 0 {
                let enemy = attacker_white != attacked_white;
                let twin = attacker_role == attacked_role && (enemy || attacker_role != PAWN);
                let color = if attacked_white { 0 } else { count / 2 };
                let input = (start + (color + place) * attacks_of[attacker_role]) as u32;
                let pair = (attacker_role | if attacker_white { 8 } else { 0 }) << 4
                    | (attacked_role | if attacked_white { 8 } else { 0 });
                tables.pairs[pair][0] = input;
                if !twin {
                    tables.pairs[pair][1] = input;
                }
            }
            attacked += 1;
        }
        start += count * attacks_of[attacker_role];
        attacker += 1;
    }
    assert!(
        start as usize == THREATS,
        "invariant: the threat input table has THREATS rows"
    );
    tables
});

/// The squares that can hold a pawn making a pair with a pawn on each
/// square: its file and the ones beside it, on ranks 2 to 7, without the
/// square itself.
static PAIRED: [u64; 64] = {
    let mut table = [0; 64];
    let mut square = 0;
    while square < 64 {
        let file = square & 7;
        let mut files = 0x0101_0101_0101_0101u64 << file;
        if file > 0 {
            files |= files >> 1;
        }
        if file < 7 {
            files |= (0x0101_0101_0101_0101u64 << file) << 1;
        }
        table[square] = files & 0x00ff_ffff_ffff_ff00 & !(1 << square);
        square += 1;
    }
    table
};

/// The squares set in a bitboard, from the lowest.
pub(super) fn squares(mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (bits != 0).then(|| {
            let square = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            square
        })
    })
}

/// A threat's input for a side whose orientation is `orient`: THREATS or
/// more where the threat has none.
pub(super) fn threat(
    side: usize,
    orient: usize,
    attacker: u8,
    from: usize,
    to: usize,
    attacked: u8,
) -> u32 {
    // Black sees both pieces with their colors swapped.
    let swap = if side == WHITE { 0 } else { 0x88 };
    let pair = (usize::from(attacker) << 4 | usize::from(attacked)) ^ swap;
    let (from, to) = (from ^ orient, to ^ orient);
    let tables = &*THREAT_TABLES;
    tables.pairs[pair][usize::from(from < to)]
        + u32::from(tables.squares[usize::from(attacker & 7)][from][to])
}

/// The rows of the pairs that the pawns `updated` make among the pawns
/// `white` and `black`, each pair once, for a side whose orientation is
/// `orient`.
pub(super) fn pairs(
    side: usize,
    orient: usize,
    updated: u64,
    white: u64,
    black: u64,
    rows: &mut super::accumulator::List,
) {
    // A pawn's number: its square from a2, the other side's pawns after
    // the side's own.
    let id = |square: usize, is_white: bool| {
        let theirs = usize::from(is_white != (side == WHITE));
        (48 * theirs + (square ^ orient)).wrapping_sub(8)
    };
    let unchanged = (white | black) & !updated;
    let mut left = updated;
    while left != 0 {
        let pawn = left.trailing_zeros() as usize;
        left &= left - 1;
        let first = id(pawn, white >> pawn & 1 != 0);
        for partner in squares(PAIRED[pawn] & (unchanged | left)) {
            let second = id(partner, white >> partner & 1 != 0);
            let (low, high) = (first.min(second), first.max(second));
            let row = THREATS + (high.wrapping_mul(high.wrapping_sub(1)) / 2).wrapping_add(low);
            // Pawns on the first or last rank, which no position holds,
            // would fall outside.
            rows.push_if(row as u32, row < THREATS + PAIRS);
        }
    }
}
