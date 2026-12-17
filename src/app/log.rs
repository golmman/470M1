//! The prove command's stderr log: levels, one line format, progress from the
//! search and the final summary. stdout is never touched here.

use std::fmt;
use std::io::{self, Write};
use std::str::FromStr;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use atomic_470m1::progress::{Observer, Progress};

use crate::app::values::ValueError;

/// How much a command logs: `error` least, `debug` most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Level {
    Error,
    Warn,
    #[default]
    Info,
    Debug,
}

impl fmt::Display for Level {
    fn fmt(&self, out: &mut fmt::Formatter) -> fmt::Result {
        out.write_str(match self {
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
        })
    }
}

impl TryFrom<String> for Level {
    type Error = ValueError;
    fn try_from(name: String) -> Result<Self, ValueError> {
        match name.as_str() {
            "error" => Ok(Level::Error),
            "warn" => Ok(Level::Warn),
            "info" => Ok(Level::Info),
            "debug" => Ok(Level::Debug),
            _ => Err(ValueError(format!(
                "is error, warn, info or debug, not {name}"
            ))),
        }
    }
}

impl FromStr for Level {
    type Err = ValueError;
    fn from_str(value: &str) -> Result<Self, ValueError> {
        Level::try_from(value.to_owned())
    }
}

impl<'de> Deserialize<'de> for Level {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Level::try_from(raw).map_err(serde::de::Error::custom)
    }
}

impl Serialize for Level {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

/// The live database counters shown in the progress line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DbMarks {
    pub facts_added: u64,
    pub entries: u64,
    pub bytes: u64,
}

/// A command's stderr logger: it knows its level, name and start instant.
pub(crate) struct Logger {
    level: Level,
    command: &'static str,
    started: Instant,
}

impl Logger {
    pub(crate) fn new(level: Level, command: &'static str) -> Logger {
        Logger {
            level,
            command,
            started: Instant::now(),
        }
    }

    pub(crate) fn debug(&mut self, message: &str) {
        self.write(Level::Debug, message);
    }

    pub(crate) fn info(&mut self, message: &str) {
        self.write(Level::Info, message);
    }

    /// Writes one progress sample, optionally with DB marks and a stop reason.
    pub(crate) fn progress_with_db(
        &mut self,
        progress: &Progress,
        db: Option<DbMarks>,
        stop: Option<&str>,
    ) {
        if !self.active() {
            return;
        }
        self.write(Level::Info, &progress_message(progress, db, stop));
    }

    fn write(&self, level: Level, message: &str) {
        if self.level < level {
            return;
        }
        let line = line(self.started.elapsed(), level, self.command, message);
        // A closed or broken stderr must not turn a result into a failure.
        let _ = writeln!(io::stderr(), "{line}");
    }
}

impl Observer for Logger {
    fn progress(&mut self, progress: &Progress) {
        if !self.active() {
            return;
        }
        self.write(Level::Info, &progress_message(progress, None, None));
    }

    fn active(&self) -> bool {
        self.level >= Level::Info
    }
}

/// One log line: `<elapsed.1f>s <level> <command>: <message>`.
pub(crate) fn line(elapsed: Duration, level: Level, command: &str, message: &str) -> String {
    format!("{:.1}s {level} {command}: {message}", elapsed.as_secs_f64())
}

/// The progress line's message, with compact counts and rounded percentages.
pub(crate) fn progress_message(
    progress: &Progress,
    db: Option<DbMarks>,
    stop: Option<&str>,
) -> String {
    let seconds = progress.elapsed.as_secs_f64();
    let rate = if seconds > 0.0 {
        (progress.nodes as f64 / seconds).round() as u64
    } else {
        0
    };
    let root = match progress.root {
        Some((proof, disproof)) => format!("{proof}/{disproof}"),
        None => "-".to_owned(),
    };
    let db = match db {
        Some(marks) => format!(
            "db facts_added {} entries {} bytes {}",
            compact(marks.facts_added),
            compact(marks.entries),
            compact(marks.bytes)
        ),
        None => "db -".to_owned(),
    };
    let mut message = format!(
        "{} nodes {}/s root {root} table {}% proofs {}% evals {} expansions {} {db}",
        compact(progress.nodes),
        compact(rate),
        percent(progress.table_fill),
        percent(progress.proofs_fill),
        compact(progress.evals),
        compact(progress.expansions),
    );
    if let Some(iteration) = progress.iteration {
        message.push_str(&format!(" iteration {iteration}"));
    }
    if progress.proofs_full {
        message.push_str(" proofs full");
    }
    if let Some(reason) = stop {
        message.push_str(&format!(" stop {reason}"));
    }
    message
}

/// The final `info` summary: the outcome, the nodes and the child evals.
pub(crate) fn summary_message(mate: Option<u32>, nodes: u64, evals: u64) -> String {
    match mate {
        Some(mate) => format!("win in {mate}, {nodes} nodes, {evals} child evals"),
        None => format!("no win, {nodes} nodes, {evals} child evals"),
    }
}

/// The final `debug` root numbers, or `-` before a combine.
pub(crate) fn root_message(root: Option<(u32, u32)>) -> String {
    match root {
        Some((proof, disproof)) => format!("root {proof}/{disproof}"),
        None => "root -".to_owned(),
    }
}

/// A count in at most three significant digits and one decimal: `999`,
/// `4.1k`, `340k`, `4.1M`.
fn compact(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{}M", decimal(value as f64 / 1_000_000.0))
    } else if value >= 1_000 {
        format!("{}k", (value as f64 / 1_000.0).round())
    } else {
        value.to_string()
    }
}

fn decimal(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

fn percent(fill: f64) -> String {
    format!("{:.0}", fill * 100.0)
}

#[cfg(test)]
mod tests {
    use super::{
        DbMarks, Level, Logger, Observer, line, progress_message, root_message, summary_message,
    };
    use atomic_470m1::progress::Progress;
    use std::time::Duration;

    fn sample() -> Progress {
        Progress {
            elapsed: Duration::from_millis(12_345),
            nodes: 4_100_000,
            evals: 12_000_000,
            expansions: 2_000_000,
            root: Some((31, 1288)),
            table_fill: 0.62,
            proofs_fill: 0.03,
            proofs_full: false,
            iteration: None,
        }
    }

    #[test]
    fn the_four_levels_parse_and_print_lowercase() {
        for (name, level) in [
            ("error", Level::Error),
            ("warn", Level::Warn),
            ("info", Level::Info),
            ("debug", Level::Debug),
        ] {
            assert_eq!(name.parse(), Ok(level));
            assert_eq!(level.to_string(), name);
        }
        assert_eq!(Level::default(), Level::Info);
        assert_eq!(
            "trace".parse::<Level>(),
            Err(crate::app::values::ValueError(
                "is error, warn, info or debug, not trace".into()
            ))
        );
    }

    #[test]
    fn progress_lines_are_exact() {
        let mut progress = sample();
        assert_eq!(
            line(
                progress.elapsed,
                Level::Info,
                "prove",
                &progress_message(&progress, None, None)
            ),
            "12.3s info prove: 4.1M nodes 332k/s root 31/1288 table 62% proofs 3% \
             evals 12M expansions 2M db -"
        );
        progress.root = None;
        assert!(progress_message(&progress, None, None).contains("root -"));
        progress.iteration = Some(2);
        progress.proofs_full = true;
        let marks = DbMarks {
            facts_added: 14_200_000,
            entries: 14_100_000,
            bytes: 284_000_000,
        };
        assert_eq!(
            progress_message(&progress, Some(marks), Some("proofs full")),
            "4.1M nodes 332k/s root - table 62% proofs 3% evals 12M expansions 2M \
             db facts_added 14.2M entries 14.1M bytes 284M iteration 2 proofs full \
             stop proofs full"
        );
    }

    #[test]
    fn summary_and_root_lines_are_exact() {
        assert_eq!(
            summary_message(Some(14), 350_430, 3_896_430),
            "win in 14, 350430 nodes, 3896430 child evals"
        );
        assert_eq!(
            summary_message(None, 1000, 2000),
            "no win, 1000 nodes, 2000 child evals"
        );
        assert_eq!(root_message(Some((371, 26_198))), "root 371/26198");
        assert_eq!(root_message(None), "root -");
    }

    /// The logger honours the observer seam: progress is active from `info`
    /// only, and a sample never reaches a quieter level.
    fn contract<O: Observer>(observer: &mut O) {
        observer.progress(&sample());
        let _ = observer.active();
    }

    #[test]
    fn the_logger_honours_the_seam_and_its_level() {
        let mut quiet = Logger::new(Level::Error, "prove");
        contract(&mut quiet);
        assert!(!quiet.active());
        let info = Logger::new(Level::Info, "prove");
        assert!(info.active());
        let debug = Logger::new(Level::Debug, "prove");
        assert!(debug.active());
    }
}
