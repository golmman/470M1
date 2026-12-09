//! The learned guide's two local inputs: the provability model and the pruned
//! `PRV2` network. They are read from `--model`/`--network` (or their TOML
//! keys), unless the binary was built with `bundled-data` and no path was
//! named: then `include_bytes!`/`include_str!` put the same bytes in the
//! binary, as the reference does it, and the per-run file read disappears;
//! the network's two weight tables are read in place, not copied out.
//!
//! The data stays out of the repository (`.gitignore`), so `bundled-data` is
//! off by default and every build without `data/` still compiles. The learned
//! guide is `prove`'s default, so such a build needs `--guide hand` (or a
//! `data/` checkout) at run time; there is no fallback to hand.

use atomic_470m1::guide;

use crate::app::config::ProveConfig;
use crate::app::digest;
use crate::app::error::Error;

#[cfg(feature = "bundled-data")]
const NETWORK: &[u8] = include_bytes!("../../data/network.nnue");
#[cfg(feature = "bundled-data")]
const MODEL: &str = include_str!("../../data/model.json");

/// The embedded `(model text, network bytes)`, or nothing in a build without
/// the feature.
#[cfg(feature = "bundled-data")]
fn embedded() -> Option<(&'static str, &'static [u8])> {
    Some((MODEL, NETWORK))
}

#[cfg(not(feature = "bundled-data"))]
fn embedded() -> Option<(&'static str, &'static [u8])> {
    None
}

/// The guide's data: the embedded copy where it applies, else the named file.
/// A named path always wins, so a user can still point at other data.
pub(crate) fn load(config: &ProveConfig) -> Result<(guide::Model, guide::Network), Error> {
    let model = match embedded() {
        Some((text, _)) if !config.model_named => {
            guide::Model::from_text(text).map_err(Error::Guide)?
        }
        _ => guide::Model::load(&config.model).map_err(Error::Guide)?,
    };
    let network = match embedded() {
        Some((_, bytes)) if !config.network_named => {
            guide::Network::from_static(bytes).map_err(Error::Guide)?
        }
        _ => guide::Network::load(&config.network).map_err(Error::Guide)?,
    };
    Ok((model, network))
}

/// The SHA-256 of the bytes actually loaded: the embedded copy when it is
/// used, else the file.
pub(crate) fn digests(config: &ProveConfig) -> Result<(String, String), Error> {
    let embedded = embedded();
    let model = match embedded {
        Some((text, _)) if !config.model_named => digest::sha256_bytes(text.as_bytes()),
        _ => digest::sha256(&config.model)?,
    };
    let network = match embedded {
        Some((_, bytes)) if !config.network_named => digest::sha256_bytes(bytes),
        _ => digest::sha256(&config.network)?,
    };
    Ok((model, network))
}
