//! A provability model: the chance that the attacker's win from a position
//! gets proven, from features the search has when it expands the position.
//! Logistic, with one set of weights for the attacker's positions and one for
//! the defender's. It may also read the network's first layer, as the
//! network's dense layers read it.
//!
//! Provenance: adapted from provari `v0.5.0`
//! (`b87d179c01ef8eae92a8ae93e4ca8b3df924dd71`) `src/model.rs`: typed errors
//! and the network's `Transformed` beside the model; see `PROVENANCE.md`.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::guide::nnue::Transformed;
use crate::guide::{Error, Reason, Result};

/// The features, all from the attacker's side, roughly within -3..3.
pub const NAMES: [&str; FEATURES] = [
    "net",
    "net_ahead",
    "net_behind",
    "material",
    "pieces",
    "touching",
    "check",
    "moves",
    "forcing",
    "strong",
    "cheapest",
    "open",
    "good",
    "losing",
    "fifty",
];
pub const FEATURES: usize = 15;
/// The network's first layer: the side to move's half, then the other's.
pub const LAYER: usize = 1024;

pub struct Model {
    attacker: Weights,
    defender: Weights,
    /// Whether the network grades the plain moves with this model: the
    /// file's `grade`, true unless it says false.
    grade: bool,
}

struct Weights {
    bias: f32,
    weights: [f32; FEATURES],
    /// Weights on the network's first layer, each output taken over 127, if
    /// the model reads it.
    layer: Option<Box<[f32; LAYER]>>,
    /// The share proven among the positions it was fitted to.
    prior: f32,
}

impl Model {
    /// Reads a model file: `{"features": [...], "attacker": {"bias": b,
    /// "weights": [...], "layer": [...]}, "defender": {...}}`, with the
    /// features named and ordered as `NAMES`; `layer`, the weights on the
    /// network's first layer, is optional, and `"grade": false` leaves the
    /// plain moves ungraded by the network, as the model was fitted.
    pub fn load(path: &Path) -> Result<Model> {
        let text = fs::read_to_string(path).map_err(|error| Error::model(path, error))?;
        Model::parse(&text).map_err(|reason| Error::model(path, reason))
    }

    /// A model from its file's text.
    pub fn from_text(text: &str) -> Result<Model> {
        Model::parse(text).map_err(|reason| Error::Model {
            path: "<model text>".into(),
            reason: reason.to_string(),
        })
    }

    fn parse(text: &str) -> std::result::Result<Model, Reason> {
        let model: Value = serde_json::from_str(text).map_err(|e| Reason(e.to_string()))?;
        let names: Vec<&str> = model["features"]
            .as_array()
            .ok_or_else(|| Reason::from("no features"))?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if names != NAMES {
            return Err(Reason::from("features differ from the prover's"));
        }
        let weights = |side: &str| -> std::result::Result<Weights, Reason> {
            let side = &model[side];
            let values: Vec<f32> = side["weights"]
                .as_array()
                .ok_or_else(|| Reason::from("no weights"))?
                .iter()
                .filter_map(Value::as_f64)
                .map(|value| value as f32)
                .collect();
            let layer = match side["layer"].as_array() {
                Some(layer) => {
                    let layer: Vec<f32> = layer
                        .iter()
                        .filter_map(Value::as_f64)
                        .map(|value| value as f32 / 127.0)
                        .collect();
                    let layer: Box<[f32; LAYER]> = layer
                        .into_boxed_slice()
                        .try_into()
                        .map_err(|_| Reason::from("wrong number of layer weights"))?;
                    Some(layer)
                }
                None => None,
            };
            Ok(Weights {
                layer,
                prior: side["prior"].as_f64().unwrap_or(0.5) as f32,
                bias: side["bias"]
                    .as_f64()
                    .ok_or_else(|| Reason::from("no bias"))? as f32,
                weights: values
                    .try_into()
                    .map_err(|_| Reason::from("wrong number of weights"))?,
            })
        };
        Ok(Model {
            attacker: weights("attacker")?,
            defender: weights("defender")?,
            grade: model["grade"].as_bool().unwrap_or(true),
        })
    }

    /// Whether the network grades the plain moves with this model.
    pub fn grades(&self) -> bool {
        self.grade
    }

    /// The share proven among the positions the model was fitted to.
    pub fn prior(&self, attacking: bool) -> f32 {
        if attacking {
            self.attacker.prior
        } else {
            self.defender.prior
        }
    }

    /// Whether the model reads the network's first layer.
    pub fn reads_layer(&self) -> bool {
        self.attacker.layer.is_some() || self.defender.layer.is_some()
    }

    /// The chance that the position is proven, given the first layer's dot
    /// for the model's arm when the model reads the first layer.
    pub fn predict(
        &self,
        attacking: bool,
        features: &[f32; FEATURES],
        layer_dot: Option<f32>,
    ) -> f32 {
        let weights = if attacking {
            &self.attacker
        } else {
            &self.defender
        };
        let mut sum = weights.bias
            + weights
                .weights
                .iter()
                .zip(features)
                .map(|(weight, feature)| weight * feature)
                .sum::<f32>();
        if let (Some(_), Some(dot)) = (&weights.layer, layer_dot) {
            sum += dot;
        }
        1.0 / (1.0 + (-sum).exp())
    }

    /// The first layer's dot for the model's arm, or 0 when that arm reads no
    /// layer. The memo keeps this beside the network's value.
    pub fn layer_dot(&self, attacking: bool, layer: &Transformed) -> f32 {
        let weights = if attacking {
            &self.attacker
        } else {
            &self.defender
        };
        weights.layer.as_deref().map_or(0.0, |w| dot(w, layer))
    }
}

/// A dot product in eight lanes, which the compiler turns into vector
/// instructions where a single running sum would stay serial: input i goes to
/// lane i % 8, each lane adds its terms in order, then the lanes are added in
/// order. Only the layer's nonzero chunks of four are read, the even ones
/// into lanes 0-3 and the odd ones into lanes 4-7. A skipped chunk's terms are
/// zeros, and adding a zero leaves a lane as it is (a lane is never -0, as it
/// starts at +0 and a sum of nonzero terms that cancel is +0), so the result
/// is the one all 1024 terms give, to the bit.
fn dot(weights: &[f32; LAYER], layer: &Transformed) -> f32 {
    let terms = |chunk: u16| {
        let at = usize::from(chunk) * 4;
        let weights: &[f32; 4] = weights[at..at + 4]
            .try_into()
            .expect("invariant: four weights");
        let values: &[u8; 4] = layer.values[at..at + 4]
            .try_into()
            .expect("invariant: four values");
        std::array::from_fn::<f32, 4, _>(|lane| weights[lane] * f32::from(values[lane]))
    };
    let add = |lanes: &mut [f32; 4], chunk: u16| {
        for (lane, term) in lanes.iter_mut().zip(terms(chunk)) {
            *lane += term;
        }
    };
    let [even, odd] = layer.nonzero();
    let both = even.len().min(odd.len());
    let (mut low, mut high) = ([0.0f32; 4], [0.0f32; 4]);
    // The two halves' sums advance side by side, each in its own order.
    for (&a, &b) in even[..both].iter().zip(&odd[..both]) {
        add(&mut low, a);
        add(&mut high, b);
    }
    for &chunk in &even[both..] {
        add(&mut low, chunk);
    }
    for &chunk in &odd[both..] {
        add(&mut high, chunk);
    }
    let lanes = [
        low[0], low[1], low[2], low[3], high[0], high[1], high[2], high[3],
    ];
    lanes.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::{LAYER, Model, dot};
    use crate::guide::Transformed;

    struct Random(u64);
    impl Random {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            self.0
        }
        fn halves(&mut self, nonzero: u64) -> [Vec<i16>; 2] {
            std::array::from_fn(|_| {
                (0..LAYER / 2)
                    .map(|_| {
                        if self.next() % 100 < nonzero {
                            (self.next() % 128) as i16
                        } else {
                            0
                        }
                    })
                    .collect()
            })
        }
    }

    /// The dot product over all 1024 terms.
    fn dense(weights: &[f32; LAYER], layer: &[u8; LAYER]) -> f32 {
        let mut lanes = [0.0f32; 8];
        for (index, (&weight, &value)) in weights.iter().zip(layer).enumerate() {
            lanes[index % 8] += weight * f32::from(value);
        }
        lanes.iter().sum()
    }

    /// Skipping the zero chunks gives the same sum to the bit, whatever the
    /// weights' signs and the layer's sparsity.
    #[test]
    fn sparse_dot_is_exact() {
        let mut random = Random(0x9e37_79b9_7f4a_7c15);
        for trial in 0..300 {
            let scale = [1e-3, 1.0, 1e3][trial % 3];
            let weights: Box<[f32; LAYER]> = (0..LAYER)
                .map(|_| ((random.next() % 2001) as f32 - 1000.0) / 127.0 * scale)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            let halves = random.halves(trial as u64 % 101);
            let first: &[i16; super::LAYER / 2] = halves[0].as_slice().try_into().unwrap();
            let second: &[i16; super::LAYER / 2] = halves[1].as_slice().try_into().unwrap();
            let mut layer = Transformed::default();
            layer.fill([first, second]);
            let expected = dense(&weights, &layer.values);
            assert_eq!(
                dot(&weights, &layer).to_bits(),
                expected.to_bits(),
                "trial {trial}"
            );
        }
    }

    #[test]
    fn a_model_without_a_layer_is_read() {
        let features: Vec<&str> = super::NAMES.to_vec();
        let weights = (0..super::FEATURES)
            .map(|index| format!("{}.5", index))
            .collect::<Vec<_>>()
            .join(",");
        let side = format!("{{\"bias\": 0.1, \"weights\": [{weights}], \"prior\": 0.4}}");
        let text = format!(
            "{{\"features\": {features:?}, \"attacker\": {side}, \"defender\": {side}, \"grade\": false}}"
        );
        let model = Model::from_text(&text).expect("a model");
        assert!(!model.reads_layer());
        assert!(!model.grades());
        assert_eq!(model.prior(true), 0.4);
    }
}
