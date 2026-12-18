//! The `--config` file and the resolved per-command configuration:
//! precedence is default < file < flag, and the whole file is validated
//! whatever the command.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::app::cli::{BenchArgs, CheckArgs, LineArgs, ProveArgs};
use crate::app::dbconfig;
use crate::app::error::Error;
use crate::app::log::Level;
use crate::app::values::{
    Evals, Guide, Megabytes, MemoMegabytes, Repeats, Seconds, Threads, Until, Workers,
};

/// A `--config` file: one optional table per command, keys as the flags
/// with `_` for `-`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigFile {
    log: Option<LogTable>,
    prove: Option<ProveTable>,
    check: Option<CheckTable>,
    line: Option<LineTable>,
    bench: Option<BenchTable>,
    pub(crate) db: Option<dbconfig::DbTable>,
}

impl ConfigFile {
    /// Reads and validates the whole file, whatever command is running.
    pub(crate) fn load(path: &Path) -> Result<ConfigFile, Error> {
        let text = fs::read_to_string(path).map_err(|error| Error::Config {
            path: path.to_owned(),
            reason: error.to_string(),
        })?;
        toml::from_str(&text).map_err(|error| Error::Config {
            path: path.to_owned(),
            reason: error.to_string(),
        })
    }

    /// The empty file: no tables, so flags and defaults decide.
    fn empty() -> ConfigFile {
        ConfigFile {
            log: None,
            prove: None,
            check: None,
            line: None,
            bench: None,
            db: None,
        }
    }
}

/// `[log]`: the level every command shares.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogTable {
    level: Option<Level>,
}

/// The file's log level, which a flag overrides.
pub(crate) fn level(file: &ConfigFile) -> Option<Level> {
    file.log.as_ref().and_then(|table| table.level)
}

/// The file or the empty file.
pub(crate) fn load(path: Option<&Path>) -> Result<ConfigFile, Error> {
    match path {
        Some(path) => ConfigFile::load(path),
        None => Ok(ConfigFile::empty()),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProveTable {
    seconds: Option<Seconds>,
    memory: Option<Megabytes>,
    memo: Option<MemoMegabytes>,
    guide: Option<Guide>,
    model: Option<PathBuf>,
    network: Option<PathBuf>,
    grade: Option<bool>,
    proofs: Option<PathBuf>,
    db: Option<PathBuf>,
    json: Option<bool>,
    data_digest: Option<bool>,
    seed: Option<u64>,
    evals: Option<Evals>,
    progress_seconds: Option<Seconds>,
    threads: Option<Threads>,
    checkpoint: Option<PathBuf>,
    resume: Option<PathBuf>,
    checkpoint_seconds: Option<Seconds>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckTable {
    workers: Option<Workers>,
    seconds: Option<Seconds>,
    compact_only: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineTable {
    pgn: Option<PathBuf>,
    until: Option<Until>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BenchTable {
    out: Option<PathBuf>,
    reference: Option<PathBuf>,
    seconds: Option<Seconds>,
    memory: Option<Megabytes>,
    guide: Option<String>,
    repeats: Option<Repeats>,
}

/// `prove`'s effective configuration; the Default impl holds today's
/// defaults. The learned guide is the product default (`G11`); a build
/// without `data/` still works with an explicit `--guide hand`.
#[derive(Serialize)]
pub(crate) struct ProveConfig {
    pub(crate) seconds: Option<Seconds>,
    pub(crate) log: Level,
    pub(crate) memory: Megabytes,
    /// The learned guide's memo in MB; `None` is automatic (1 MB), `Some(0)` off.
    pub(crate) memo: Option<MemoMegabytes>,
    pub(crate) guide: Guide,
    pub(crate) model: PathBuf,
    pub(crate) network: PathBuf,
    /// Whether `--model`/`--network` (or their TOML keys) named a path; a
    /// `bundled-data` build uses its embedded copy only when it did not.
    #[serde(skip)]
    pub(crate) model_named: bool,
    #[serde(skip)]
    pub(crate) network_named: bool,
    pub(crate) grade: bool,
    pub(crate) proofs: Option<PathBuf>,
    pub(crate) db: Option<PathBuf>,
    pub(crate) json: bool,
    pub(crate) data_digest: bool,
    pub(crate) seed: u64,
    pub(crate) evals: Option<Evals>,
    pub(crate) progress_seconds: Seconds,
    pub(crate) threads: Threads,
    pub(crate) checkpoint: Option<PathBuf>,
    pub(crate) resume: Option<PathBuf>,
    pub(crate) checkpoint_seconds: Seconds,
    /// `Some(reason)` only when the thread default fell back on a failed probe.
    #[serde(skip)]
    pub(crate) threads_note: Option<String>,
}

impl Default for ProveConfig {
    fn default() -> Self {
        let (threads, threads_note) = Threads::available(std::thread::available_parallelism());
        ProveConfig {
            seconds: None,
            log: Level::Info,
            memory: Megabytes(192),
            memo: None,
            guide: Guide::Model,
            model: PathBuf::from("data/model.json"),
            network: PathBuf::from("data/network.nnue"),
            model_named: false,
            network_named: false,
            grade: false,
            proofs: None,
            db: None,
            json: false,
            data_digest: false,
            seed: 0,
            evals: None,
            progress_seconds: Seconds(1.0),
            threads,
            threads_note,
            checkpoint: None,
            resume: None,
            checkpoint_seconds: Seconds(300.0),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct CheckConfig {
    pub(crate) workers: Workers,
    pub(crate) log: Level,
    pub(crate) seconds: Option<Seconds>,
    pub(crate) compact_only: bool,
}

impl Default for CheckConfig {
    fn default() -> Self {
        CheckConfig {
            workers: Workers(1),
            log: Level::Info,
            seconds: None,
            compact_only: false,
        }
    }
}

#[derive(Default, Serialize)]
pub(crate) struct LineConfig {
    pub(crate) pgn: Option<PathBuf>,
    pub(crate) log: Level,
    pub(crate) until: Option<Until>,
}

#[derive(Serialize)]
pub(crate) struct BenchConfig {
    pub(crate) out: Option<PathBuf>,
    pub(crate) log: Level,
    pub(crate) reference: PathBuf,
    pub(crate) seconds: Seconds,
    pub(crate) memory: Megabytes,
    pub(crate) guide: String,
    pub(crate) repeats: Repeats,
}

impl Default for BenchConfig {
    fn default() -> Self {
        BenchConfig {
            out: None,
            log: Level::Info,
            reference: PathBuf::from(std::env::var("PROVARI").unwrap_or_else(|_| "provari".into())),
            seconds: Seconds(10.0),
            memory: Megabytes(192),
            guide: "hand".into(),
            repeats: Repeats(3),
        }
    }
}

/// flag.or(file).unwrap_or(default), per field; booleans switch on.
pub(crate) fn prove(file: &ConfigFile, args: &ProveArgs, log: Level) -> ProveConfig {
    let table = file.prove.as_ref();
    let default = ProveConfig::default();
    let threads = args.threads.or(table.and_then(|t| t.threads));
    let model = args.model.clone().or(table.and_then(|t| t.model.clone()));
    let network = args
        .network
        .clone()
        .or(table.and_then(|t| t.network.clone()));
    ProveConfig {
        seconds: args.seconds.or(table.and_then(|t| t.seconds)),
        log,
        memory: args
            .memory
            .or(table.and_then(|t| t.memory))
            .unwrap_or(default.memory),
        memo: args.memo.or(table.and_then(|t| t.memo)),
        guide: args
            .guide
            .or(table.and_then(|t| t.guide))
            .unwrap_or(default.guide),
        model: model.clone().unwrap_or(default.model),
        network: network.clone().unwrap_or(default.network),
        model_named: model.is_some(),
        network_named: network.is_some(),
        grade: args.grade || table.and_then(|t| t.grade).unwrap_or(default.grade),
        proofs: args.proofs.clone().or(table.and_then(|t| t.proofs.clone())),
        db: args.db.clone().or(table.and_then(|t| t.db.clone())),
        json: args.json || table.and_then(|t| t.json).unwrap_or(default.json),
        data_digest: args.data_digest
            || table
                .and_then(|t| t.data_digest)
                .unwrap_or(default.data_digest),
        seed: args
            .seed
            .or(table.and_then(|t| t.seed))
            .unwrap_or(default.seed),
        evals: args.evals.or(table.and_then(|t| t.evals)),
        progress_seconds: args
            .progress_seconds
            .or(table.and_then(|t| t.progress_seconds))
            .unwrap_or(default.progress_seconds),
        // A flag or a key answers for itself; only an absent one inherits the
        // resolved default and, on a failed probe, its note.
        threads: threads.unwrap_or(default.threads),
        threads_note: threads.map_or(default.threads_note, |_| None),
        checkpoint: args
            .checkpoint
            .clone()
            .or(table.and_then(|t| t.checkpoint.clone())),
        resume: args.resume.clone().or(table.and_then(|t| t.resume.clone())),
        checkpoint_seconds: args
            .checkpoint_seconds
            .or(table.and_then(|t| t.checkpoint_seconds))
            .unwrap_or(default.checkpoint_seconds),
    }
}

pub(crate) fn check(file: &ConfigFile, args: &CheckArgs, log: Level) -> CheckConfig {
    let table = file.check.as_ref();
    let default = CheckConfig::default();
    CheckConfig {
        workers: args
            .workers
            .or(table.and_then(|t| t.workers))
            .unwrap_or(default.workers),
        seconds: args.seconds.or(table.and_then(|t| t.seconds)),
        compact_only: args.compact_only
            || table
                .and_then(|t| t.compact_only)
                .unwrap_or(default.compact_only),
        log,
    }
}

pub(crate) fn line(file: &ConfigFile, args: &LineArgs, log: Level) -> LineConfig {
    let table = file.line.as_ref();
    LineConfig {
        pgn: args.pgn.clone().or(table.and_then(|t| t.pgn.clone())),
        log,
        until: args.until.or(table.and_then(|t| t.until)),
    }
}

/// `out` may come from the file; with neither it is a usage error.
pub(crate) fn bench(file: &ConfigFile, args: &BenchArgs, log: Level) -> Result<BenchConfig, Error> {
    let table = file.bench.as_ref();
    let default = BenchConfig::default();
    let config = BenchConfig {
        out: args.out.clone().or(table.and_then(|t| t.out.clone())),
        log,
        reference: args
            .reference
            .clone()
            .or(table.and_then(|t| t.reference.clone()))
            .unwrap_or(default.reference),
        seconds: args
            .seconds
            .or(table.and_then(|t| t.seconds))
            .unwrap_or(default.seconds),
        memory: args
            .memory
            .or(table.and_then(|t| t.memory))
            .unwrap_or(default.memory),
        guide: args
            .guide
            .clone()
            .or(table.and_then(|t| t.guide.clone()))
            .unwrap_or(default.guide),
        repeats: args
            .repeats
            .or(table.and_then(|t| t.repeats))
            .unwrap_or(default.repeats),
    };
    if config.out.is_none() {
        return Err(Error::Usage("bench needs --out FILE".into()));
    }
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(grade: bool, guide: Option<Guide>) -> ProveArgs {
        ProveArgs {
            fen: "4k3/8/8/8/8/8/8/4K3 w - - 0 1".into(),
            seconds: None,
            memory: None,
            memo: None,
            guide,
            model: None,
            network: None,
            grade,
            proofs: None,
            db: None,
            json: true,
            data_digest: false,
            seed: None,
            evals: None,
            progress_seconds: None,
            threads: None,
            checkpoint: None,
            resume: None,
            checkpoint_seconds: None,
        }
    }

    #[test]
    fn grade_resolves_default_then_file_then_flag() {
        let empty = ConfigFile::empty();
        let resolved = prove(&empty, &args(false, None), Level::Info);
        assert!(!resolved.grade);
        assert_eq!(
            resolved.guide,
            Guide::Model,
            "the learned guide is the default"
        );
        let resolved = prove(&empty, &args(false, Some(Guide::Hand)), Level::Info);
        assert_eq!(resolved.guide, Guide::Hand, "the flag still wins");

        let file: ConfigFile = toml::from_str("[prove]\nguide = \"hand\"\n").unwrap();
        let resolved = prove(&file, &args(false, None), Level::Info);
        assert_eq!(resolved.guide, Guide::Hand, "the file beats the default");
        let resolved = prove(&file, &args(false, Some(Guide::Model)), Level::Info);
        assert_eq!(resolved.guide, Guide::Model, "the flag beats the file");

        let file: ConfigFile = toml::from_str("[prove]\ngrade = true\n").unwrap();
        let resolved = prove(&file, &args(false, None), Level::Info);
        assert!(resolved.grade, "the file turns grading on");
        let resolved = prove(&file, &args(true, Some(Guide::Model)), Level::Info);
        assert!(resolved.grade, "the file and the flag agree");

        let file: ConfigFile = toml::from_str("[prove]\ngrade = false\n").unwrap();
        let resolved = prove(&file, &args(true, Some(Guide::Model)), Level::Info);
        assert!(resolved.grade, "the flag overrides the file");
    }

    #[test]
    fn threads_resolves_flag_file_then_machine() {
        let empty = ConfigFile::empty();
        let resolved = prove(&empty, &args(false, None), Level::Info);
        let (want, _) = Threads::available(std::thread::available_parallelism());
        assert_eq!(
            resolved.threads, want,
            "no flag and no key resolves to the machine's count"
        );
        assert_eq!(
            resolved.threads_note, None,
            "the probe succeeds on this host"
        );

        let file: ConfigFile = toml::from_str("[prove]\nthreads = 3\n").unwrap();
        let resolved = prove(&file, &args(false, None), Level::Info);
        assert_eq!(resolved.threads, Threads(3), "the key beats the machine");
        assert_eq!(resolved.threads_note, None);

        let mut flagged = args(false, None);
        flagged.threads = Some(Threads(2));
        let resolved = prove(&file, &flagged, Level::Info);
        assert_eq!(resolved.threads, Threads(2), "the flag beats the key");
        assert_eq!(resolved.threads_note, None);

        let file: ConfigFile = toml::from_str("[prove]\nthreads = 1\n").unwrap();
        let resolved = prove(&file, &flagged, Level::Info);
        assert_eq!(resolved.threads, Threads(2), "the flag beats threads = 1");
    }
}
