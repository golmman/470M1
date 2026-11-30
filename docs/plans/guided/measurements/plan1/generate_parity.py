#!/usr/bin/env python3
"""Generates `tests/fixtures/model-parity.json` from the pinned provari source.

The fixture pins the learned guide's bit-exact values: the network's value,
its transformed first layer and both sides' model predictions, with and
without the layer. It is generated once, from
`provari v0.5.0` (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`), and never
from this repository's port. `PROVARI_SRC` names the pinned checkout.

Usage: PROVARI_SRC=/tmp/provari-probe \
  python3 docs/plans/guided/measurements/plan1/generate_parity.py
"""

from __future__ import annotations

import os
import subprocess
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[5]
SOURCE = Path(os.environ.get("PROVARI_SRC", "/tmp/provari-probe"))
NETWORK = Path(os.environ.get("NETWORK", REPO / "data" / "network.nnue"))
MODEL = Path(os.environ.get("MODEL", REPO / "data" / "model.json"))
OUT = REPO / "tests" / "fixtures" / "model-parity.json"

GENERATOR = r'''
use std::path::Path;
use provari::model::{Model, FEATURES};
use provari::nnue::{Accumulator, Network, Transformed};

fn main() {
    let network_path = std::env::args().nth(1).expect("network path");
    let model_path = std::env::args().nth(2).expect("model path");
    let network = Network::load(Path::new(&network_path)).expect("network");
    let model = Model::load(Path::new(&model_path)).expect("model");
    let fens = [
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
        "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
        "6rk/8/8/8/8/8/4P3/6QK w - - 0 1",
        "6qk/8/8/8/8/8/8/6RK b - - 0 1",
        "r1b1kbnr/ppp3pp/n4q2/3pppN1/1P1PP3/8/P1P2PPP/RNBQKB1R w KQkq - 0 1",
    ];
    let mut cases = Vec::new();
    for (index, fen) in fens.iter().enumerate() {
        let atomic = provari::position(fen).expect(fen);
        let pos = provari::board::Position::from_atomic(&atomic);
        let value = network.evaluate(&pos);
        let layer = network.evaluate_layer(&pos);
        let mut acc = Accumulator::default();
        network.refresh(&pos, &mut acc);
        let mut transformed = Transformed::default();
        network.transform(&acc, &pos, &mut transformed);
        let features: [f32; FEATURES] =
            std::array::from_fn(|i| (i as f32 - 7.0) / 10.0 + index as f32 / 100.0);
        cases.push(serde_json::json!({
            "fen": fen,
            "value": value,
            "layer": layer.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            "features": features,
            "attacker_dense_bits": model.predict(true, &features, None).to_bits(),
            "attacker_layer_bits": model.predict(true, &features, Some(&transformed)).to_bits(),
            "defender_dense_bits": model.predict(false, &features, None).to_bits(),
            "defender_layer_bits": model.predict(false, &features, Some(&transformed)).to_bits(),
        }));
    }
    let document = serde_json::json!({
        "source": "provari v0.5.0 b87d179c01ef8eae92a8ae93e4ca8b3df924dd71",
        "network_sha256": "3d76258c556ce216d088f89ff094dadab4310e3838110c64f66049b6ab5c40b1",
        "model_sha256": "51be8f472304ce535a385ad88906c75a976e5c8d2b267162bd9818a59231882b",
        "cases": cases,
    });
    println!("{}", serde_json::to_string_pretty(&document).unwrap());
}
'''


def main() -> None:
    if not (SOURCE / "src" / "model.rs").is_file():
        raise SystemExit(f"missing pinned source at {SOURCE}: set PROVARI_SRC")
    for path in (NETWORK, MODEL):
        if not path.is_file():
            raise SystemExit(f"missing data {path}: run data/fetch.sh")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "Cargo.toml").write_text(
            "[package]\n"
            "name = \"parity-gen\"\n"
            "version = \"0.1.0\"\n"
            "edition = \"2024\"\n\n"
            "[dependencies]\n"
            f"provari = {{ path = {str(SOURCE)!r} }}\n"
            "serde_json = \"1\"\n"
        )
        (root / "src" / "main.rs").write_text(GENERATOR)
        result = subprocess.run(
            ["cargo", "run", "--quiet", "--manifest-path", str(root / "Cargo.toml"),
             "--", str(NETWORK), str(MODEL)],
            capture_output=True, text=True, check=True,
        )
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(result.stdout)
    print(f"wrote {OUT} ({len(result.stdout)} bytes)")


if __name__ == "__main__":
    main()
