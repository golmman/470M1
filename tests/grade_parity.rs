//! The grade step's bit-exact chain: a quiet move's first layer, its
//! transform and the dense stacks equal the network's evaluation of the
//! position after the move. The network is a local input, so a checkout
//! without `data/` skips; any difference is a veto.

use std::path::Path;

use atomic_470m1::guide::{Accumulator, Network, Transformed};
use atomic_470m1::moves::Mover;

const FENS: &[&str] = &[
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
    "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
    "6rk/8/8/8/8/8/4P3/6QK w - - 0 1",
    "6qk/8/8/8/8/8/8/6RK b - - 0 1",
    "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1",
];

#[test]
fn a_quiet_move_chain_matches_playing_the_move() {
    let path = Path::new("data/network.nnue");
    if !path.is_file() {
        return;
    }
    let network = Network::load(path).expect("the network");
    let mut checked = 0;
    for fen in FENS {
        let pos = atomic_470m1::position(fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
        let mover = Mover::new(&pos);
        let mut parent = Accumulator::default();
        network.refresh(&pos, &mut parent).expect("refresh");
        let mut quiet = Accumulator::default();
        let mut transformed = Transformed::default();
        for &m in pos.pseudo_legal().as_slice() {
            if !mover.plain(m) || !mover.legal(m) {
                continue;
            }
            let them = pos.turn().flip();
            network
                .update_quiet(&parent, m.from(), m.to(), &mut quiet)
                .expect("update_quiet");
            network.transform_for(&quiet, them, &mut transformed);
            let chain = network.output_for(&transformed, &quiet, them);
            let played = network.evaluate(&pos.play(m)).expect("evaluate");
            assert_eq!(chain, played, "{fen}: {m:?}");
            checked += 1;
        }
    }
    assert!(checked > 0, "no quiet move was checked");
}
