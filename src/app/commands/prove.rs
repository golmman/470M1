//! `prove FEN`: searches one position for a win and writes its proof.

mod db;

use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use atomic_470m1::board::Position;
use atomic_470m1::progress::{Observer, Progress};
use atomic_470m1::proofs::{NoSink, ProofSink};
use atomic_470m1::{dfpn, format, position};

use crate::app::checkpoint as checkpoint_file;
use crate::app::cli::ProveArgs;
use crate::app::commands::{config_value, print_line};
use crate::app::config::{self, ConfigFile};
use crate::app::data;
use crate::app::error::Error;
use crate::app::log::{self, Level, Logger};
use crate::app::signal;
use crate::app::values::Guide;
use crate::app::{Status, write};

/// The unbounded deadline an absent `--seconds` stands for.
const UNBOUNDED: Duration = Duration::from_secs(60 * 60 * 24 * 365);

pub(crate) fn run(file: &ConfigFile, args: &ProveArgs, log: Level) -> Result<Status, Error> {
    let config = config::prove(file, args, log);
    if config.grade && config.guide != Guide::Model {
        return Err(Error::Usage(
            "--grade needs --guide model, not --grade with another guide".into(),
        ));
    }
    if config.data_digest && !config.json {
        return Err(Error::Usage(
            "--data-digest needs --json: the digests are JSON fields".into(),
        ));
    }
    let threads = config.threads.0;
    // The proofs are counted per thread, as each keeps its own candidates.
    let needed = dfpn::proofs_needed(config.seconds.map(|s| s.0), None) * threads;
    let stop = signal::Stop::install()?.flag();
    // The guide is a type parameter of the search, not a value it branches on:
    // each arm monomorphises the same body. Only the learned guide takes a
    // memo from the proof share; the hand guide and the control keep the
    // historical split.
    match config.guide {
        Guide::Hand => {
            let memory = dfpn::split(config.memory.0, needed);
            prove_with(dfpn::Hand, &config, args, None, memory, 0, stop)
        }
        Guide::None => {
            let memory = dfpn::split(config.memory.0, needed);
            prove_with(dfpn::NoGuide, &config, args, None, memory, 0, stop)
        }
        Guide::Model => {
            let (model, network) = data::load(&config)?;
            // The digests are evidence, not search input: they are opt-in so
            // a timed run never pays the two SHA-256 passes over 69 MB. The
            // bench driver hashes the same files out of band, once per
            // session, and `env.json` records them.
            let checkpointing = config.checkpoint.is_some() || config.resume.is_some();
            let digests = if checkpointing || (config.json && config.data_digest) {
                Some(data::digests(&config)?)
            } else {
                None
            };
            let memory = dfpn::plan(config.memory.0, needed, config.memo.map(|memo| memo.0));
            // Each thread's helper memo gets its share of the plan's memo.
            let memo_bytes = prev_power_of_two((memory.memo_mb << 20) / threads);
            let guide = dfpn::ModelGuide::new(model, network)
                .with_grade(config.grade)
                .with_memo_bytes(memo_bytes);
            prove_with(
                guide,
                &config,
                args,
                digests,
                (memory.table_mb, memory.proofs_mb),
                memory.memo_mb,
                stop,
            )
        }
    }
}

/// The largest power of two not above `bytes`, or 0.
fn prev_power_of_two(bytes: usize) -> usize {
    if bytes == 0 {
        0
    } else {
        1 << (usize::BITS - 1 - bytes.leading_zeros())
    }
}

/// `run`'s body, for one guide: the search and the proof it writes.
#[allow(clippy::too_many_arguments)]
fn prove_with<G: dfpn::Guide + Send>(
    guide: G,
    config: &config::ProveConfig,
    args: &ProveArgs,
    digests: Option<(String, String)>,
    memory: (usize, usize),
    plan_memo_mb: usize,
    stop: Arc<AtomicBool>,
) -> Result<Status, Error> {
    let root = position(&args.fen).map_err(Error::Position)?;
    let checkpointing = config.checkpoint.is_some() || config.resume.is_some();
    if checkpointing && config.threads.0 != 1 {
        return Err(Error::Usage(
            "--checkpoint and --resume need --threads 1: exact resume is single-threaded".into(),
        ));
    }
    if let Some(path) = &config.proofs {
        write::check_target(path)?;
    }
    if let Some(path) = &config.checkpoint {
        write::check_target(path)?;
    }
    let resume = match &config.resume {
        Some(path) => Some(checkpoint_file::choose(path)?),
        None => None,
    };
    if let Some(chosen) = &resume {
        let current = meta_for(
            config,
            &root,
            digests.as_ref(),
            memory,
            plan_memo_mb,
            (0, 0),
        );
        chosen
            .header
            .meta
            .check_config(&current)
            .map_err(Error::Checkpoint)?;
    }
    let resume_prefix = resume.as_ref().and_then(|chosen| {
        chosen.header.meta.db_path.as_ref().map(|_| {
            (
                chosen.header.meta.db_prefix_bytes,
                chosen.header.meta.db_prefix_entries,
            )
        })
    });
    let database = match &config.db {
        Some(path) => {
            write::check_target(path)?;
            Some(db::Db::open_with(path, resume_prefix)?)
        }
        None => None,
    };
    let started = Instant::now();
    let deadline = match config.seconds {
        Some(seconds) => started
            .checked_add(
                Duration::try_from_secs_f64(seconds.0)
                    .map_err(|_| Error::Usage(format!("--seconds is too large: {}", seconds.0)))?,
            )
            .ok_or_else(|| Error::Usage(format!("--seconds is too large: {}", seconds.0)))?,
        None => started + UNBOUNDED,
    };
    let mut logger = Logger::new(config.log, "prove");
    if let Some(note) = &config.threads_note {
        logger.debug(&format!(
            "threads: 1, the available cores are unknown: {note}"
        ));
    }
    logger.debug(&format!("searching {}", args.fen));
    if let Some(database) = &database {
        database.root_lookup(root.hash(), root.halfmoves());
    }
    match database {
        Some(database) => {
            let sink = database.sink();
            run_search(
                guide,
                config,
                &root,
                digests,
                memory,
                plan_memo_mb,
                config.threads.0,
                started,
                deadline,
                &mut logger,
                sink,
                Some(&database),
                stop,
                resume.as_ref(),
            )
        }
        None => run_search(
            guide,
            config,
            &root,
            digests,
            memory,
            plan_memo_mb,
            config.threads.0,
            started,
            deadline,
            &mut logger,
            NoSink,
            None,
            stop,
            resume.as_ref(),
        ),
    }
}

/// The checkpoint metadata describing this run; `db_prefix` is the database
/// committed prefix its warm snapshot came from.
fn meta_for(
    config: &config::ProveConfig,
    root: &Position,
    digests: Option<&(String, String)>,
    (table_mb, proofs_mb): (usize, usize),
    memo_mb: usize,
    db_prefix: (u64, u64),
) -> dfpn::CheckpointMeta {
    let guide = match config.guide {
        Guide::Hand => "hand",
        Guide::None => "none",
        Guide::Model => "model",
    };
    let (model_digest, network_digest) = match digests {
        Some((model, network)) => (model.clone(), network.clone()),
        None => (String::new(), String::new()),
    };
    dfpn::CheckpointMeta {
        root_fen: root.to_fen(),
        attacker: dfpn::CheckpointMeta::attacker_name(root),
        guide: guide.into(),
        grade: config.grade,
        seed: config.seed,
        model_digest,
        network_digest,
        memory_mb: config.memory.0,
        table_mb,
        proofs_mb,
        memo_mb,
        eval_limit: config.evals.map(|evals| evals.0),
        move_limit: None,
        db_path: config.db.as_ref().map(|path| path.display().to_string()),
        db_prefix_bytes: db_prefix.0,
        db_prefix_entries: db_prefix.1,
    }
}

/// One search body for the no-database and database sink types.
#[allow(clippy::too_many_arguments)]
fn run_search<G: dfpn::Guide + Send, S: ProofSink + Clone>(
    guide: G,
    config: &config::ProveConfig,
    root: &Position,
    digests: Option<(String, String)>,
    (table, proof_mb): (usize, usize),
    plan_memo_mb: usize,
    threads: usize,
    started: Instant,
    deadline: Instant,
    logger: &mut Logger,
    sink: S,
    database: Option<&db::Db>,
    stop: Arc<AtomicBool>,
    resume: Option<&checkpoint_file::Chosen>,
) -> Result<Status, Error> {
    let shown = config_value(config)?;
    let grade = guide.grades();
    let progress_every = Duration::try_from_secs_f64(config.progress_seconds.0).map_err(|_| {
        Error::Usage(format!(
            "--progress-seconds is too large: {}",
            config.progress_seconds.0
        ))
    })?;
    let live = database.map(db::Db::live);
    let mut observer = ProveObserver { logger, live };
    let mut search = dfpn::Dfpn::try_with_sink(
        root,
        guide,
        deadline,
        (table, proof_mb),
        &mut observer,
        threads,
        sink,
    )
    .map_err(Error::Memory)?;
    search.set_seed(config.seed);
    search.set_stop(stop);
    search.set_progress_every(progress_every);
    if let Some(evals) = config.evals {
        search.set_eval_limit(evals.0);
    }
    let checkpointing = config.checkpoint.is_some() || config.resume.is_some();
    let db_prefix = database.map(db::Db::prefix).unwrap_or((0, 0));
    let meta = meta_for(
        config,
        root,
        digests.as_ref(),
        (table, proof_mb),
        plan_memo_mb,
        db_prefix,
    );
    let mut checkpoint_logger = Logger::new(config.log, "prove");
    let mut generation = 0u64;
    let mut writes = 0u64;
    let mut last_bytes = 0u64;
    let mut last_write_ms = 0u64;
    let mut recovered = false;
    let mut recovered_tail_bytes = 0u64;
    if let Some(chosen) = resume {
        let mut file = File::open(&chosen.path).map_err(|source| {
            Error::Checkpoint(dfpn::CheckpointError::Io {
                op: "open resumed checkpoint",
                path: Some(chosen.path.display().to_string()),
                source,
            })
        })?;
        let info = search
            .restore_checkpoint(&meta, &mut file, chosen.file_len)
            .map_err(Error::Checkpoint)?;
        generation = info.generation;
        last_bytes = info.bytes;
        recovered = chosen.recovered;
        recovered_tail_bytes = chosen.tail_bytes;
        if recovered {
            checkpoint_logger.info(&format!(
                "checkpoint recovered previous generation {} ({} bytes from a torn tail)",
                generation, recovered_tail_bytes
            ));
        } else {
            checkpoint_logger.debug(&format!(
                "checkpoint resumed generation {} ({} bytes)",
                generation, info.bytes
            ));
        }
    }
    let moves = if checkpointing {
        let every = if config.checkpoint.is_some() {
            Some(
                Duration::try_from_secs_f64(config.checkpoint_seconds.0).map_err(|_| {
                    Error::Usage(format!(
                        "--checkpoint-seconds is too large: {}",
                        config.checkpoint_seconds.0
                    ))
                })?,
            )
        } else {
            None
        };
        search.enable_resumable(every);
        loop {
            match search.solve_or_pause(root) {
                dfpn::SolveOutcome::Finished(moves) => break moves,
                dfpn::SolveOutcome::Paused => {
                    if let Some(path) = &config.checkpoint {
                        generation += 1;
                        let started_write = Instant::now();
                        let info = checkpoint_file::write(&search, &meta, generation, path)
                            .map_err(Error::Checkpoint)?;
                        let ms = started_write.elapsed().as_millis() as u64;
                        writes += 1;
                        last_bytes = info.bytes;
                        last_write_ms = ms;
                        checkpoint_logger.debug(&format!(
                            "checkpoint generation {} bytes {} write_ms {} path {}",
                            info.generation,
                            info.bytes,
                            ms,
                            path.display()
                        ));
                    }
                }
            }
        }
    } else {
        search.solve(root)
    };
    let elapsed = started.elapsed().as_millis() as u64;
    let drained = match database {
        Some(database) => Some(database.drain()?),
        None => None,
    };
    let mut written = None;
    if let (Some(_), Some(path)) = (moves, &config.proofs) {
        let (header, bytes) = format::encode(root, root.turn(), |pos| {
            let key = (pos.hash(), pos.halfmoves());
            search.winning_move(pos, &key)
        })
        .map_err(Error::Proof)?;
        write::atomic(path, &bytes).map_err(|source| Error::Write {
            path: path.clone(),
            source,
        })?;
        written = Some(header);
    }
    let (db_value, final_marks) = match (database, drained) {
        (Some(database), Some(drained)) => {
            let counts = database.counts(drained);
            let marks = database.live().marks();
            (
                counts.to_json(),
                Some(log::DbMarks {
                    facts_added: marks.facts_added,
                    entries: marks.entries,
                    bytes: marks.bytes,
                }),
            )
        }
        _ => (Value::Null, None),
    };
    let mate = written.as_ref().map_or(moves, |header| Some(header.moves));
    let final_progress = search.snapshot();
    let root_numbers = search.root_numbers;
    let interrupted = search.interrupted();
    let proofs_full = search.proofs_full();
    let reason = stop_reason(
        moves,
        root_numbers,
        interrupted,
        proofs_full,
        config,
        search.evals,
    );
    let mut result = json!({
        "found": moves.is_some(),
        "mate": mate,
        "nodes": search.nodes,
        "child_evals": search.evals,
        "expansions": search.expansions,
        "ms": elapsed,
        "stop": reason,
        "interrupted": interrupted,
        "root": root_json(root_numbers),
        "table_fill": final_progress.table_fill,
        "proofs_fill": final_progress.proofs_fill,
        "iteration": final_progress.iteration,
        "guide": config.guide,
        "grade": grade,
        "seed": config.seed,
        "config": shown,
        "db": db_value,
    });
    if let Some(header) = &written {
        result["proof_moves"] = json!(header.positions);
        result["proof_path"] = json!(config.proofs);
    }
    if let Some((model, network)) = digests {
        result["model_sha256"] = json!(model);
        result["network_sha256"] = json!(network);
    }
    if root_numbers.is_some_and(|(_, disproof)| disproof == 0) && moves.is_none() {
        result["refuted"] = json!(true);
    }
    if proofs_full && moves.is_none() {
        result["error"] = json!("the proofs filled their memory: give more --memory");
    }
    let (nodes, evals) = (search.nodes, search.evals);
    let memo = search.memo_stats();
    drop(search);
    drop(observer);
    // `memo_mb` reports the plan's share regardless of threads; the
    // counters stay thread 0's own.
    let (memo_hits, memo_lookups) = memo.map_or((0, 0), |stats| (stats.hits, stats.lookups));
    result["memo_mb"] = json!(plan_memo_mb);
    result["memo_hits"] = json!(memo_hits);
    result["memo_lookups"] = json!(memo_lookups);
    if checkpointing {
        let path = config
            .checkpoint
            .as_ref()
            .map(|path| path.display().to_string());
        result["checkpoint"] = json!({
            "path": path,
            "generation": generation,
            "writes": writes,
            "bytes": last_bytes,
            "last_write_ms": last_write_ms,
            "resumed": config.resume.is_some(),
            "recovered": recovered,
            "recovered_tail_bytes": recovered_tail_bytes,
        });
    }
    logger.info(&log::summary_message(mate, nodes, evals));
    logger.debug(&log::root_message(root_numbers));
    logger.progress_with_db(&final_progress, final_marks, Some(reason));
    if config.json {
        print_line(&result.to_string())?;
    } else {
        print_line(&format!("config: {}", text_config(&result["config"])))?;
        if moves.is_some() {
            print_line(&format!(
                "win in {} attacker moves, {} nodes, {} ms",
                mate.unwrap_or(0),
                nodes,
                elapsed
            ))?;
        } else if result.get("refuted").and_then(Value::as_bool) == Some(true) {
            print_line(&format!(
                "no win: refuted after {} nodes, {} ms",
                nodes, elapsed
            ))?;
        } else {
            print_line(&format!(
                "no win found after {} nodes, {} ms (stop: {reason})",
                nodes, elapsed
            ))?;
        }
    }
    Ok(Status::Ok)
}

/// The app observer: the logger plus the lock-free live database counters.
struct ProveObserver<'a> {
    logger: &'a mut Logger,
    live: Option<db::Live>,
}

impl Observer for ProveObserver<'_> {
    fn progress(&mut self, progress: &Progress) {
        if !self.logger.active() {
            return;
        }
        let marks = self.live.as_ref().map(|live| {
            let marks = live.marks();
            log::DbMarks {
                facts_added: marks.facts_added,
                entries: marks.entries,
                bytes: marks.bytes,
            }
        });
        self.logger.progress_with_db(progress, marks, None);
    }

    fn active(&self) -> bool {
        self.logger.active()
    }
}

fn root_json(root: Option<(u32, u32)>) -> Value {
    match root {
        Some((proof, disproof)) => json!([proof, disproof]),
        None => Value::Null,
    }
}

fn stop_reason(
    moves: Option<u32>,
    root: Option<(u32, u32)>,
    interrupted: bool,
    proofs_full: bool,
    config: &config::ProveConfig,
    evals: u64,
) -> &'static str {
    if moves.is_some() {
        "win"
    } else if root.is_some_and(|(_, disproof)| disproof == 0) {
        "refuted"
    } else if interrupted {
        "interrupted"
    } else if proofs_full {
        "proofs full"
    } else if config.evals.is_some_and(|limit| evals >= limit.0) {
        "evals"
    } else if config.seconds.is_some() {
        "deadline"
    } else {
        "stopped"
    }
}

/// `k=v` pairs in the config's key order: null is `none`, strings raw.
fn text_config(config: &Value) -> String {
    let mut pairs = Vec::new();
    if let Some(map) = config.as_object() {
        for (key, value) in map {
            if key == "db" && value.is_null() {
                continue;
            }
            let shown = match value {
                Value::Null => "none".to_owned(),
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            pairs.push(format!("{key}={shown}"));
        }
    }
    pairs.join(" ")
}

#[cfg(test)]
mod tests {
    use super::stop_reason;
    use crate::app::config::ProveConfig;
    use crate::app::values::{Evals, Seconds};

    #[test]
    fn stop_reason_names_every_stop() {
        let config = ProveConfig::default();
        assert_eq!(
            stop_reason(Some(3), Some((0, 7)), false, false, &config, 100),
            "win"
        );
        assert_eq!(
            stop_reason(None, Some((9, 0)), false, false, &config, 100),
            "refuted"
        );
        assert_eq!(
            stop_reason(None, Some((9, 7)), true, true, &config, 100),
            "interrupted"
        );
        assert_eq!(
            stop_reason(None, Some((9, 7)), false, true, &config, 100),
            "proofs full"
        );
        let evals = ProveConfig {
            evals: Some(Evals(100)),
            ..Default::default()
        };
        assert_eq!(
            stop_reason(None, Some((9, 7)), false, false, &evals, 100),
            "evals"
        );
        let deadline = ProveConfig {
            seconds: Some(Seconds(1.0)),
            ..Default::default()
        };
        assert_eq!(
            stop_reason(None, Some((9, 7)), false, false, &deadline, 100),
            "deadline"
        );
    }
}
