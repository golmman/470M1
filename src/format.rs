//! The compact proof format of `docs/proof-format.md`, the prover's side: a
//! proof written from the search's moves, and read back for `line`.
//!
//! Adapted from provari `bceb1ee1faf7d9cf2422eb89c931be69ae30619d`
//! Size note: this is a copied/adapted upstream module, kept whole by plan1;
//! see `PROVENANCE.md`.
//! (`src/format.rs`): tablebase verdicts removed; a header with
//! `tablebases > 0` cannot be walked here. The move order, LEB128 indices,
//! zstd frame and header fields are unchanged.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::board::{Move, Position};
use crate::moves;
use crate::types::{self, Color, Role, castle_king_to, castle_side};

/// The format's version.
const VERSION: u64 = 1;
/// The zstd level proofs are written at: smaller than the fast levels, and
/// still quick.
const LEVEL: i32 = 19;

/// Why a proof cannot be written or read.
#[derive(Debug)]
pub enum Error {
    /// A proof file could not be read.
    Read { path: PathBuf, source: io::Error },
    /// JSON is malformed, or a needed field is missing.
    Json(String),
    /// A zstd frame is damaged, or cannot be written.
    Zstd(String),
    /// The header is not one this format knows.
    Header(String),
    /// A position in the proof is not one a game reaches.
    Position(String),
    /// A move in the proof is not legal where it is played.
    Move(String),
    /// A proof walk failed.
    Walk(String),
    /// The proof needs tablebases, which cannot be walked here.
    Tablebases(String),
    /// The proof does not match its own header or file.
    Mismatch(String),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Read { path, source } => write!(out, "{}: {source}", path.display()),
            Error::Json(message)
            | Error::Zstd(message)
            | Error::Header(message)
            | Error::Position(message)
            | Error::Move(message)
            | Error::Walk(message)
            | Error::Tablebases(message)
            | Error::Mismatch(message) => write!(out, "{message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// A compact proof's header.
pub struct Header {
    pub root: String,
    /// The side the proof wins for, named only where it is not the side to
    /// move at the root.
    pub attacker: Option<Color>,
    /// The most pieces a tablebase verdict may have, 0 for none.
    pub tablebases: usize,
    /// The proof's length in attacker moves.
    pub moves: u32,
    /// The moves written.
    pub positions: u64,
}

/// The move of every attacker position a proof proves, by hash.
pub type Strategy = HashMap<u64, Option<Move>>;

/// Where a walk's winning moves come from: the search's proof table through
/// a closure, a table-backed source, or (with `proof-db`) a store. Every
/// implementation returns the move the walk must play in an attacker position,
/// or `None` when it has none; the walk checks legality and the format's order.
pub trait ProofSource {
    /// The winning move for an attacker position, if one is recorded.
    fn winning_move(&mut self, pos: &Position) -> Option<Move>;
}

/// A closure over the search's proofs is a source.
impl<F: FnMut(&Position) -> Option<Move>> ProofSource for F {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        (self)(pos)
    }
}

/// A closure, wrapped so that it is a `ProofSource` by a concrete impl: Rust
/// cannot infer a closure's signature through the blanket impl above, so the
/// closure-taking `walk`/`encode` keep their call sites and hand the walk this
/// wrapper. A store calls `walk_source`/`encode_source` directly.
struct Closure<F>(F);

impl<F: FnMut(&Position) -> Option<Move>> ProofSource for Closure<F> {
    fn winning_move(&mut self, pos: &Position) -> Option<Move> {
        (self.0)(pos)
    }
}

/// How a game stands for the attacker.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Won,
    /// Over otherwise, or at the 50-move limit.
    Failed,
    Open,
}

/// How the game stands under the prover's Atomic rules: a king exploded, a
/// mate, a stalemate, too little material for either side to win, the
/// 50-move limit. `legal` holds the side to move's legal moves.
fn judge(pos: &Position, attacker: Color, legal: &[Move]) -> State {
    if pos.king(attacker.flip()).is_none() {
        return State::Won;
    }
    if pos.king(attacker).is_none() {
        return State::Failed;
    }
    if legal.is_empty() {
        return if pos.in_check() && pos.turn() != attacker {
            State::Won
        } else {
            State::Failed
        };
    }
    if moves::cannot_win(pos, Color::White) && moves::cannot_win(pos, Color::Black) {
        return State::Failed;
    }
    if pos.halfmoves() >= 100 {
        return State::Failed;
    }
    State::Open
}

/// Whether the attacker's move just played won at once: the defender's king
/// exploded, which only a capture does, or the defender mated, which only a
/// check does.
fn won_at_once(next: &Position, attacker: Color, capture: bool, check: bool) -> bool {
    (capture && next.king(attacker.flip()).is_none()) || (check && !moves::has_legal_move(next))
}

/// A move's number in the format's order: the square it leaves, the square it
/// reaches (the king's, castling), its promotion.
fn number(pos: &Position, m: Move) -> u32 {
    let to = if m.is_castle() {
        castle_king_to(castle_side(m.to() < m.from()), pos.turn())
    } else {
        m.to()
    };
    let promotion = match m.promotion() {
        None => 0,
        Some(Role::Knight) => 1,
        Some(Role::Bishop) => 2,
        Some(Role::Rook) => 3,
        Some(_) => 4,
    };
    (m.from() as u32 * 64 + to as u32) * 5 + promotion
}

fn is_capture(pos: &Position, m: Move) -> bool {
    m.is_en_passant()
        || pos
            .piece_at(m.to())
            .is_some_and(|piece| piece.color() != Some(pos.turn()))
}

/// Where a walk's moves come from: the search's when writing, the file's
/// when reading. `choose` returns the index of the move in `moves`, the
/// position's legal moves in the format's order.
trait Chooser {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error>;
}

struct Walk<C> {
    attacker: Color,
    chooser: C,
    /// Each position proven, by hash, at the highest counter yet, with its
    /// length then.
    proven: HashMap<u64, (u32, u32)>,
    /// The move of each position proven at its highest counter, if kept.
    strategy: Option<Strategy>,
    /// The positions of the line being walked, by hash: one met again ends
    /// the walk, as a proof cannot repeat a position.
    line: HashSet<u64>,
}

impl<C: Chooser> Walk<C> {
    fn root(&mut self, root: &Position) -> Result<u32, Error> {
        let legal = root.legal_moves();
        match judge(root, self.attacker, &legal) {
            State::Won => Ok(0),
            State::Failed => Err(Error::Walk(format!(
                "the root is over or at the 50-move limit: {}",
                root.to_fen()
            ))),
            State::Open if root.turn() == self.attacker => self.attacker_to_move(root, legal),
            State::Open => self.defender_to_move(root, legal),
        }
    }

    fn attacker_to_move(&mut self, pos: &Position, legal: Vec<Move>) -> Result<u32, Error> {
        let (hash, counter) = (pos.hash(), pos.halfmoves());
        if let Some(&(highest, length)) = self.proven.get(&hash)
            && counter <= highest
        {
            return Ok(length);
        }
        if !self.line.insert(hash) {
            return Err(Error::Walk(format!("a line repeats {}", pos.to_fen())));
        }
        let (length, m) = self.prove(pos, legal)?;
        self.line.remove(&hash);
        if self
            .proven
            .get(&hash)
            .is_none_or(|&(highest, _)| counter > highest)
        {
            self.proven.insert(hash, (counter, length));
            if let Some(strategy) = &mut self.strategy {
                strategy.insert(hash, m);
            }
        }
        Ok(length)
    }

    /// Proves an attacker position: its length, and its move.
    fn prove(&mut self, pos: &Position, legal: Vec<Move>) -> Result<(u32, Option<Move>), Error> {
        // Checks first, then the format's order, which tells every move
        // apart. The positions after the moves are made again where needed,
        // which costs less than keeping them all.
        let mut moves: Vec<(bool, u32, Move)> = Vec::with_capacity(legal.len());
        for &m in &legal {
            let next = pos.play(m);
            let check = next.in_check();
            if won_at_once(&next, self.attacker, is_capture(pos, m), check) {
                return Ok((1, Some(m)));
            }
            moves.push((!check, number(pos, m), m));
        }
        moves.sort_unstable_by_key(|&(quiet, number, _)| (quiet, number));
        for &(_, _, m) in moves.iter().take_while(|&&(quiet, ..)| !quiet) {
            if let Some(length) = self.wins_in_two(&pos.play(m)) {
                return Ok((length, Some(m)));
            }
        }
        let mut ordered = legal;
        ordered.clear();
        ordered.extend(moves.iter().map(|&(.., m)| m));
        let m = ordered[self.chooser.choose(pos, &ordered)?];
        let next = pos.play(m);
        let replies = next.legal_moves();
        Ok((1 + self.defender_to_move(&next, replies)?, Some(m)))
    }

    /// Whether a check leaves the defender lost at once whatever it does,
    /// and the length then.
    fn wins_in_two(&self, pos: &Position) -> Option<u32> {
        let replies = pos.legal_moves();
        if judge(pos, self.attacker, &replies) != State::Open {
            return None;
        }
        let mut longest = 0;
        for reply in replies {
            let next = pos.play(reply);
            let legal = next.legal_moves();
            if judge(&next, self.attacker, &legal) != State::Open {
                return None;
            }
            if !self.capture_wins(&next, &legal) {
                return None;
            }
            longest = 1;
        }
        Some(1 + longest)
    }

    fn capture_wins(&self, pos: &Position, legal: &[Move]) -> bool {
        legal.iter().any(|&m| {
            is_capture(pos, m) && {
                let next = pos.play(m);
                won_at_once(&next, self.attacker, true, next.in_check())
            }
        })
    }

    fn defender_to_move(&mut self, pos: &Position, mut replies: Vec<Move>) -> Result<u32, Error> {
        match judge(pos, self.attacker, &replies) {
            State::Won => return Ok(0),
            State::Failed => {
                return Err(Error::Walk(format!(
                    "the line ends without the attacker winning: {}",
                    pos.to_fen()
                )));
            }
            State::Open => {}
        }
        if !self.line.insert(pos.hash()) {
            return Err(Error::Walk(format!("a line repeats {}", pos.to_fen())));
        }
        // No two moves share a number.
        replies.sort_unstable_by_key(|&m| number(pos, m));
        let mut longest = 0;
        for reply in replies {
            let next = pos.play(reply);
            let legal = next.legal_moves();
            if judge(&next, self.attacker, &legal) != State::Open {
                return Err(Error::Walk(format!(
                    "a defence ends the line without the attacker winning: {}",
                    pos.to_fen()
                )));
            }
            longest = longest.max(self.attacker_to_move(&next, legal)?);
        }
        self.line.remove(&pos.hash());
        Ok(longest)
    }
}

/// The source's moves, written as their indices.
struct FromSearch<S: ProofSource> {
    source: S,
    indices: Vec<u32>,
}

impl<S: ProofSource> Chooser for FromSearch<S> {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error> {
        let m = self
            .source
            .winning_move(pos)
            .ok_or_else(|| Error::Walk(format!("no winning move recorded for {}", pos.to_fen())))?;
        let index = moves.iter().position(|legal| *legal == m).ok_or_else(|| {
            Error::Move(format!(
                "the recorded move is not legal in {}",
                pos.to_fen()
            ))
        })?;
        self.indices.push(index as u32);
        Ok(index)
    }
}

/// A file's moves, read in order.
struct FromFile<'a> {
    indices: &'a [u32],
    next: usize,
}

impl Chooser for FromFile<'_> {
    fn choose(&mut self, pos: &Position, moves: &[Move]) -> Result<usize, Error> {
        let index = *self
            .indices
            .get(self.next)
            .ok_or_else(|| Error::Move("the proof's moves run out".to_owned()))?
            as usize;
        self.next += 1;
        if index >= moves.len() {
            return Err(Error::Move(format!(
                "move {index} of {} in {}",
                moves.len(),
                pos.to_fen()
            )));
        }
        Ok(index)
    }
}

/// A proof of `root` as the bytes of its file, and its header.
pub fn encode(
    root: &Position,
    attacker: Color,
    source: impl FnMut(&Position) -> Option<Move>,
) -> Result<(Header, Vec<u8>), Error> {
    encode_source(root, attacker, Closure(source))
}

/// `encode` for any proof source: a proof table, a closure's, or a store's.
pub fn encode_source(
    root: &Position,
    attacker: Color,
    source: impl ProofSource,
) -> Result<(Header, Vec<u8>), Error> {
    let (header, indices) = walk_source(root, attacker, source)?;
    let bytes = file(&header, &indices)?;
    Ok((header, bytes))
}

/// Walks a proof of `attacker`'s win from `root`, whoever is to move there,
/// with the move `source` gives in each attacker position that needs one:
/// its header, length included, and its moves.
pub fn walk(
    root: &Position,
    attacker: Color,
    source: impl FnMut(&Position) -> Option<Move>,
) -> Result<(Header, Vec<u32>), Error> {
    walk_source(root, attacker, Closure(source))
}

/// `walk` for any proof source.
pub fn walk_source(
    root: &Position,
    attacker: Color,
    source: impl ProofSource,
) -> Result<(Header, Vec<u32>), Error> {
    let board = root.clone();
    let mut walk = Walk {
        attacker,
        chooser: FromSearch {
            source,
            indices: Vec::new(),
        },
        proven: HashMap::new(),
        strategy: None,
        line: HashSet::new(),
    };
    let length = walk.root(&board)?;
    let indices = walk.chooser.indices;
    let header = Header {
        root: root.to_fen(),
        attacker: (attacker != board.turn()).then_some(attacker),
        tablebases: 0,
        moves: length,
        positions: indices.len() as u64,
    };
    Ok((header, indices))
}

/// A proof's file: its header line, then its moves in a zstd frame.
pub fn file(header: &Header, indices: &[u32]) -> Result<Vec<u8>, Error> {
    let mut body = Vec::with_capacity(indices.len());
    for &index in indices {
        if index < 128 {
            body.push(index as u8);
        } else {
            body.push((index & 127) as u8 | 128);
            body.push((index >> 7) as u8);
        }
    }
    // With zstd's checksum, so that a damaged file shows as damaged.
    let body = zstd::bulk::Compressor::new(LEVEL)
        .and_then(|mut compressor| {
            compressor.include_checksum(true)?;
            compressor.compress(&body)
        })
        .map_err(|e| Error::Zstd(format!("cannot compress: {e}")))?;
    let mut bytes = header_line(header).into_bytes();
    bytes.push(b'\n');
    bytes.extend(body);
    Ok(bytes)
}

/// A proof in JSON lines as the bytes of a compact one, its moves taken by
/// position and counter, as the lines list them; JSON lines prove wins for
/// the side to move.
pub fn encode_jsonl(text: &str) -> Result<(Header, Vec<u8>), Error> {
    let parse = |fen: &str| -> Result<Position, Error> {
        crate::position(fen)
            .map_err(|error| Error::Position(format!("an illegal position {fen}: {error}")))
    };
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let head: Value = serde_json::from_str(
        lines
            .next()
            .ok_or_else(|| Error::Json("an empty proof".to_owned()))?,
    )
    .map_err(|e| Error::Json(e.to_string()))?;
    let root = parse(
        head["root"]
            .as_str()
            .ok_or_else(|| Error::Header("a proof without its root".to_owned()))?,
    )?;
    let mut moves = HashMap::new();
    for line in lines {
        let entry: Value = serde_json::from_str(line).map_err(|e| Error::Json(e.to_string()))?;
        let Some(uci) = entry["move"].as_str() else {
            continue;
        };
        let pos = parse(
            entry["fen"]
                .as_str()
                .ok_or_else(|| Error::Header("a line without its position".to_owned()))?,
        )?;
        let m =
            Move::from_uci(&pos, uci).ok_or_else(|| Error::Move(format!("{uci} is not legal")))?;
        moves.insert((pos.hash(), pos.halfmoves()), m);
    }
    let attacker = root.turn();
    encode(&root, attacker, |pos| {
        moves.get(&(pos.hash(), pos.halfmoves())).copied()
    })
}

/// The header line, `provari` first so that a file shows what it is, and the
/// attacker only where it is not the side to move.
fn header_line(header: &Header) -> String {
    let attacker = header.attacker.map_or(String::new(), |attacker| {
        format!(r#","attacker":"{}""#, types::color_name(attacker))
    });
    format!(
        r#"{{"provari":{VERSION},"variant":"atomic","root":{}{attacker},"tablebases":{},"moves":{},"positions":{}}}"#,
        json!(header.root),
        header.tablebases,
        header.moves,
        header.positions
    )
}

/// A proof in this format: its header and moves; none for a proof in JSON
/// lines.
pub fn read(path: &Path) -> Result<Option<(Header, Vec<u32>)>, Error> {
    let bytes = fs::read(path).map_err(|source| Error::Read {
        path: path.to_owned(),
        source,
    })?;
    decode(&bytes)
}

/// A proof's header and moves from the bytes of its file; none for JSON
/// lines.
pub fn decode(bytes: &[u8]) -> Result<Option<(Header, Vec<u32>)>, Error> {
    let Some(end) = bytes.iter().take(4096).position(|&byte| byte == b'\n') else {
        return Ok(None);
    };
    let Ok(head) = serde_json::from_slice::<Value>(&bytes[..end]) else {
        return Ok(None);
    };
    if head.get("provari").is_none() {
        return Ok(None);
    }
    if head["provari"] != VERSION || head["variant"] != "atomic" {
        return Err(Error::Header(format!(
            "not a proof this version reads: {head}"
        )));
    }
    let number = |key: &str| {
        head[key]
            .as_u64()
            .ok_or_else(|| Error::Header(format!("a bad {key}")))
    };
    let attacker = head
        .get("attacker")
        .map(|attacker| {
            attacker
                .as_str()
                .and_then(types::parse_color)
                .ok_or_else(|| Error::Header("a bad attacker".to_owned()))
        })
        .transpose()?;
    let header = Header {
        root: head["root"]
            .as_str()
            .ok_or_else(|| Error::Header("a bad root".to_owned()))?
            .to_owned(),
        attacker,
        tablebases: number("tablebases")? as usize,
        moves: number("moves")? as u32,
        positions: number("positions")?,
    };
    let body = zstd::bulk::decompress(&bytes[end + 1..], header.positions as usize * 2 + 1)
        .map_err(|e| Error::Zstd(format!("a damaged proof: {e}")))?;
    let mut indices = Vec::with_capacity(header.positions as usize);
    let mut body = body.iter();
    while let Some(&first) = body.next() {
        if first < 128 {
            indices.push(u32::from(first));
        } else {
            let second = *body
                .next()
                .ok_or_else(|| Error::Zstd("a damaged proof: a move cut short".to_owned()))?;
            indices.push(u32::from(first & 127) | u32::from(second) << 7);
        }
    }
    if indices.len() as u64 != header.positions {
        return Err(Error::Mismatch(
            "a damaged proof: the moves do not match the header".to_owned(),
        ));
    }
    Ok(Some((header, indices)))
}

/// Walks a proof back into its root, its attacker, and the move of every
/// attacker position it proves: the moves written and those its settled
/// positions take.
pub fn strategy(header: &Header, indices: &[u32]) -> Result<(Position, Color, Strategy), Error> {
    if header.tablebases > 0 {
        return Err(Error::Tablebases(format!(
            "the proof needs the tablebases up to {} pieces",
            header.tablebases
        )));
    }
    let root = crate::position(&header.root)
        .map_err(|e| Error::Position(format!("an illegal root: {e}")))?;
    let board = root.clone();
    let attacker = match header.attacker {
        None => board.turn(),
        Some(attacker) if attacker != board.turn() => attacker,
        Some(_) => {
            return Err(Error::Header(
                "the header names the side to move as the attacker".to_owned(),
            ));
        }
    };
    let mut walk = Walk {
        attacker,
        chooser: FromFile { indices, next: 0 },
        proven: HashMap::new(),
        strategy: Some(Strategy::new()),
        line: HashSet::new(),
    };
    let length = walk.root(&board)?;
    if walk.chooser.next != indices.len() || length != header.moves {
        return Err(Error::Mismatch(
            "the proof does not match its header".to_owned(),
        ));
    }
    Ok((root, attacker, walk.strategy.unwrap_or_default()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{
        Header, ProofSource, State, decode, encode, encode_jsonl, is_capture, judge, number,
        strategy, walk, walk_source, won_at_once,
    };
    use crate::board::Move;
    use crate::board::Position;
    use crate::types::{Color, Role, castle_king_to, castle_side};

    #[cfg(test)]
    fn state(pos: &Position, attacker: Color) -> State {
        judge(pos, attacker, &pos.legal_moves())
    }

    /// A mate in 4, in JSON lines: a quiet knight move first, so that the
    /// compact format writes 6 moves.
    #[cfg(test)]
    pub const SMALL: &str = r#"{"moves":4,"root":"rnbqkb1r/1pp1n1pp/p2p4/3P1pN1/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 0 1"}
{"fen":"rnbqkb1r/1pp1n1pp/p2p4/3P1pN1/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 0 1","move":"g5f7"}
{"fen":"rnb1kb1r/1ppqnNpp/p2p4/3P1p2/4p2P/2N5/PPP1PPP1/R1BQKB1R w KQkq - 2 2","move":"c1g5"}
{"fen":"rnb1kbnr/1ppq1Npp/p2p4/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p2p2n1/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p1np4/3P1pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 4 3","move":"g5e7"}
{"fen":"rnb1kb1r/1ppq1Npp/p2p4/5pB1/4p2P/2N5/PPP1PPP1/R2QKB1R w KQkq - 0 3","move":"g5e7"}
"#;

    /// SMALL's win from the position after the attacker's first move, with the
    /// defender to move there, so that the header names the attacker.
    #[cfg(test)]
    pub fn small_defended() -> (Header, Vec<u8>) {
        let (_, bytes) = encode_jsonl(SMALL).unwrap();
        let (header, indices) = decode(&bytes).unwrap().unwrap();
        let (root, attacker, moves) = strategy(&header, &indices).unwrap();
        let key = root.hash();
        let after = root.play(moves[&key].unwrap());
        encode(&after, attacker, |pos| {
            moves.get(&pos.hash()).copied().flatten()
        })
        .unwrap()
    }

    #[test]
    fn reads_back_what_it_writes() {
        let (header, bytes) = encode_jsonl(SMALL).unwrap();
        assert_eq!((header.moves, header.positions), (4, 6));
        let (read, indices) = decode(&bytes).unwrap().unwrap();
        assert_eq!((read.moves, read.positions), (4, 6));
        assert_eq!(read.root, header.root);
        assert_eq!(read.attacker, None);
        let (root, attacker, moves) = strategy(&read, &indices).unwrap();
        assert_eq!(attacker, Color::White);
        let first = moves[&root.hash()].unwrap();
        assert_eq!(first.to_uci(), "g5f7");
    }

    #[test]
    fn proves_a_win_for_the_side_not_to_move() {
        let (header, bytes) = small_defended();
        assert_eq!(
            (header.attacker, header.moves, header.positions),
            (Some(Color::White), 3, 5)
        );
        let line = r#"{"provari":1,"variant":"atomic","root":"rnbqkb1r/1pp1nNpp/p2p4/3P1p2/4p2P/2N5/PPP1PPP1/R1BQKB1R b KQkq - 1 1","attacker":"white","tablebases":0,"moves":3,"positions":5}"#;
        assert!(bytes.starts_with(format!("{line}\n").as_bytes()));
        let (read, indices) = decode(&bytes).unwrap().unwrap();
        assert_eq!(read.attacker, Some(Color::White));
        let (root, attacker, moves) = strategy(&read, &indices).unwrap();
        assert_eq!((root.turn(), attacker), (Color::Black, Color::White));
        let (_, first) = encode_jsonl(SMALL).unwrap();
        let (first, first_indices) = decode(&first).unwrap().unwrap();
        let (first_root, _, first_moves) = strategy(&first, &first_indices).unwrap();
        assert!(!moves.contains_key(&first_root.hash()));
        assert_eq!(moves.len(), first_moves.len() - 1);
        assert!(moves.iter().all(|(key, m)| first_moves.get(key) == Some(m)));
        let mut named = read;
        named.attacker = Some(Color::Black);
        let error = strategy(&named, &indices).err();
        assert_eq!(
            error.map(|error| error.to_string()).as_deref(),
            Some("the header names the side to move as the attacker")
        );
        let mut bad = line.replace("white", "red").into_bytes();
        bad.extend(&bytes[line.len()..]);
        assert_eq!(
            decode(&bad).err().map(|error| error.to_string()).as_deref(),
            Some("a bad attacker")
        );
    }

    /// A proof source backed by a table, as the store will be.
    struct TableSource {
        moves: std::collections::HashMap<u64, Option<Move>>,
    }

    impl ProofSource for TableSource {
        fn winning_move(&mut self, pos: &Position) -> Option<Move> {
            self.moves.get(&pos.hash()).copied().flatten()
        }
    }

    fn small_strategy() -> (
        Position,
        Color,
        std::collections::HashMap<u64, Option<Move>>,
    ) {
        let (_, bytes) = encode_jsonl(SMALL).unwrap();
        let (header, indices) = decode(&bytes).unwrap().unwrap();
        strategy(&header, &indices).unwrap()
    }

    /// The seam's contract: a closure and a table-backed source are
    /// interchangeable, and a source that has no move or an illegal one is
    /// the walk's error, never a written proof.
    #[test]
    fn every_proof_source_gives_the_same_indices() {
        let (root, attacker, moves) = small_strategy();
        let (by_closure, closure_indices) = walk(&root, attacker, |pos| {
            moves.get(&pos.hash()).copied().flatten()
        })
        .unwrap();
        let source = TableSource { moves };
        let (by_table, table_indices) = walk_source(&root, attacker, source).unwrap();
        assert_eq!(closure_indices, table_indices);
        assert_eq!(by_closure.moves, by_table.moves);
        assert_eq!(by_closure.positions, by_table.positions);
        assert_eq!(by_closure.root, by_table.root);
        assert_eq!(by_closure.attacker, by_table.attacker);
    }

    #[test]
    fn an_exhausted_source_is_a_walk_error() {
        let (root, attacker, _) = small_strategy();
        let error = walk(&root, attacker, |_| None).err();
        assert!(
            matches!(&error, Some(super::Error::Walk(message))
                if message.starts_with("no winning move recorded for ")),
            "{error:?}"
        );
    }

    #[test]
    fn an_illegal_move_is_a_move_error() {
        let (root, attacker, _) = small_strategy();
        let error = walk(&root, attacker, |_| Some(Move::default())).err();
        assert!(
            matches!(&error, Some(super::Error::Move(message))
                if message.starts_with("the recorded move is not legal in ")),
            "{error:?}"
        );
    }

    /// The proof order follows the rules: checks first, then the format's
    /// number, and a move that wins at once is the state `judge` reports.
    #[test]
    fn orders_and_judges_consistently() {
        let starts = [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "rn2k2r/pp3ppp/2p5/3pP3/8/2N5/PPP2PPP/R3K2R w KQkq d6 0 1",
            "r3k2r/1P4pp/8/2pP4/8/8/p5PP/R3K2R w KQkq c6 0 1",
            "rnbqkbnr/ppppp1p1/5p2/7p/8/4PN2/PPPP1PPP/RNBQKB1R w KQkq - 0 1",
            "r3k2r/8/8/3qQ3/8/8/8/R3K2R b KQkq - 0 1",
            "8/2P5/8/3k4/8/3K4/5p2/8 w - - 0 1",
            "rnb1kb1r/p1qppp1p/1pp5/6p1/P2P1QnP/N1P2P2/1P2P1P1/R1B1KBNR b KQkq - 1 10",
            "8/8/8/8/8/2k5/8/K1B5 w - - 98 80",
        ];
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        for start in starts {
            for _ in 0..20 {
                let mut pos = Position::from_fen(start).unwrap();
                for _ in 0..80 {
                    let ordered: Vec<_> = pos
                        .legal_moves()
                        .into_iter()
                        .map(|m| ((!pos.play(m).in_check(), number(&pos, m)), m))
                        .collect();
                    let mut sorted = ordered.clone();
                    sorted.sort_by_key(|(key, _)| *key);
                    let sorted: Vec<String> = sorted.into_iter().map(|(_, m)| m.to_uci()).collect();
                    let mut expected: Vec<String> =
                        ordered.iter().map(|(_, m)| m.to_uci()).collect();
                    let mut unique = expected.clone();
                    unique.sort();
                    unique.dedup();
                    assert_eq!(unique.len(), expected.len(), "a duplicate proof number");
                    expected.sort_by_key(|text| {
                        let m = Move::from_uci(&pos, text).expect("a generated move");
                        let to = if m.is_castle() {
                            let side = castle_side(m.to() < m.from());
                            castle_king_to(side, pos.turn())
                        } else {
                            m.to()
                        };
                        let promotion = match m.promotion() {
                            None => 0,
                            Some(Role::Knight) => 1,
                            Some(Role::Bishop) => 2,
                            Some(Role::Rook) => 3,
                            Some(_) => 4,
                        };
                        (
                            !pos.play(m).in_check(),
                            (m.from() as u32 * 64 + to as u32) * 5 + promotion,
                        )
                    });
                    assert_eq!(sorted, expected, "{start}");
                    for &m in &pos.legal_moves() {
                        let next = pos.play(m);
                        assert_eq!(
                            won_at_once(&next, pos.turn(), is_capture(&pos, m), next.in_check()),
                            state(&next, pos.turn()) == State::Won,
                            "{start}"
                        );
                    }
                    let moves = pos.legal_moves();
                    if state(&pos, pos.turn()) != State::Open || moves.is_empty() {
                        break;
                    }
                    seed = seed
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    pos = pos.play(moves[(seed >> 33) as usize % moves.len()]);
                }
            }
        }
    }
}
