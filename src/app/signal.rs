//! The `prove` stop latch: SIGINT and SIGTERM set one shared atomic, read by
//! the search only at its wall tick. Where signals are absent the latch is
//! never set.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::app::error::Error;

/// The shared stop flag, installed once before a search.
#[derive(Clone)]
pub(crate) struct Stop {
    flag: Arc<AtomicBool>,
}

impl Stop {
    /// Installs SIGINT and SIGTERM handlers that latch `flag` true; a second
    /// signal latches the same flag and does not interrupt the drain.
    pub(crate) fn install() -> Result<Stop, Error> {
        let flag = Arc::new(AtomicBool::new(false));
        #[cfg(unix)]
        {
            use signal_hook::consts::signal::{SIGINT, SIGTERM};
            signal_hook::flag::register(SIGINT, Arc::clone(&flag)).map_err(Error::Signal)?;
            signal_hook::flag::register(SIGTERM, Arc::clone(&flag)).map_err(Error::Signal)?;
        }
        Ok(Stop { flag })
    }

    /// The latch the search reads at its wall tick.
    pub(crate) fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.flag)
    }
}
