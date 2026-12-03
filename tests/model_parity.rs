//! The learned guide's bit-exact parity with provari `v0.5.0`: a fixture
//! generated once from the pinned source (`measurements/plan1/`), with each
//! case's network value, transformed first layer and model predictions.
//!
//! The network and model are local inputs; without `data/` the test skips,
//! because `cargo test` needs no network. With them, any difference is a veto.

use std::path::Path;

use atomic_470m1::guide::{FEATURES, Model, Network, Transformed};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/model-parity.json")).expect("the parity fixture")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[test]
fn network_and_model_match_the_pinned_source() {
    let (network_path, model_path) = (Path::new("data/network.nnue"), Path::new("data/model.json"));
    if !network_path.is_file() || !model_path.is_file() {
        return;
    }
    let network = Network::load(network_path).expect("the network");
    let model = Model::from_text(&std::fs::read_to_string(model_path).expect("the model file"))
        .expect("the model");
    let document = fixture();
    for case in document["cases"].as_array().expect("cases") {
        let fen = case["fen"].as_str().expect("fen");
        let pos = atomic_470m1::position(fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
        let value = network.evaluate(&pos).expect("value");
        assert_eq!(
            value,
            case["value"].as_i64().unwrap() as i32,
            "{fen}: value"
        );
        let layer = network.evaluate_layer(&pos).expect("layer");
        assert_eq!(hex(&layer), case["layer"].as_str().unwrap(), "{fen}: layer");
        let mut accumulator = atomic_470m1::guide::Accumulator::default();
        network.refresh(&pos, &mut accumulator).expect("refresh");
        let mut transformed = Transformed::default();
        network.transform(&accumulator, &pos, &mut transformed);
        assert_eq!(
            hex(&transformed.values),
            case["layer"].as_str().unwrap(),
            "{fen}: transformed"
        );
        let features: [f32; FEATURES] = case["features"]
            .as_array()
            .expect("features")
            .iter()
            .map(|value| value.as_f64().unwrap() as f32)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        for (attacking, dense, with_layer) in [
            (true, "attacker_dense_bits", "attacker_layer_bits"),
            (false, "defender_dense_bits", "defender_layer_bits"),
        ] {
            assert_eq!(
                model.predict(attacking, &features, None).to_bits(),
                case[dense].as_u64().unwrap() as u32,
                "{fen}: {dense}"
            );
            assert_eq!(
                model
                    .predict(
                        attacking,
                        &features,
                        Some(model.layer_dot(attacking, &transformed)),
                    )
                    .to_bits(),
                case[with_layer].as_u64().unwrap() as u32,
                "{fen}: {with_layer}"
            );
        }
    }
}
