//! The command line, as clap sees it: flags are `Option`s so the resolver
//! can tell absent from given, and every option validates as it parses.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::app::dbconfig::Attacker;
use crate::app::log::Level;
use crate::app::values::{
    Evals, Guide, Megabytes, MemoMegabytes, Repeats, Seconds, Threads, Until, Workers,
};

const AFTER_HELP: &str = "\
Exit codes:
  0  success (including \"no win found\")
  1  a checked proof is invalid, or `line` on an invalid proof
  2  usage or configuration error
  3  runtime failure: I/O, memory, a failed sub-process or thread,
     a closed stdout";

#[derive(Parser)]
#[command(
    name = "470MI",
    version,
    about = "Proves forced wins in Atomic chess.",
    arg_required_else_help = true,
    after_help = AFTER_HELP
)]
pub(crate) struct Cli {
    /// a TOML file of per-command settings
    #[arg(long, global = true, value_name = "FILE")]
    pub(crate) config: Option<PathBuf>,
    /// the stderr log level
    #[arg(
        long,
        global = true,
        value_name = "LEVEL",
        conflicts_with_all = ["quiet", "verbose"]
    )]
    pub(crate) log: Option<Level>,
    /// log errors only
    #[arg(short = 'q', long, global = true, conflicts_with_all = ["log", "verbose"])]
    pub(crate) quiet: bool,
    /// log debug lines too
    #[arg(short = 'v', long, global = true, conflicts_with_all = ["log", "quiet"])]
    pub(crate) verbose: bool,
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// searches one position for a win
    Prove(ProveArgs),
    /// measures the reference side of a corpus
    Bench(BenchArgs),
    /// verifies proofs, independently of the search
    Check(CheckArgs),
    /// shows a proof's lines
    Line(LineArgs),
    /// inspects, verifies, compacts or exports a proof database
    Db(DbArgs),
    /// prints the version
    Version,
}

#[derive(Args)]
pub(crate) struct ProveArgs {
    /// the position to search, as a FEN
    pub(crate) fen: String,
    /// a search budget
    #[arg(long, value_name = "S", allow_hyphen_values = true)]
    pub(crate) seconds: Option<Seconds>,
    /// the search's memory label
    #[arg(long, value_name = "MB", allow_hyphen_values = true)]
    pub(crate) memory: Option<Megabytes>,
    /// the learned guide's memo in MB; absent is automatic (1 MB), 0 turns it off
    #[arg(long, value_name = "MB", allow_hyphen_values = true)]
    pub(crate) memo: Option<MemoMegabytes>,
    /// the move-ordering guide
    #[arg(long, value_name = "GUIDE")]
    pub(crate) guide: Option<Guide>,
    /// the provability model for --guide model
    #[arg(long, value_name = "FILE")]
    pub(crate) model: Option<PathBuf>,
    /// the pruned SFNNv20 network for --guide model
    #[arg(long, value_name = "FILE")]
    pub(crate) network: Option<PathBuf>,
    /// let the network grade the delayed plain moves
    #[arg(long)]
    pub(crate) grade: bool,
    /// where the proof is written
    #[arg(long, value_name = "PATH")]
    pub(crate) proofs: Option<PathBuf>,
    /// the proof database to read and add to
    #[arg(long, value_name = "PATH")]
    pub(crate) db: Option<PathBuf>,
    /// print one JSON line
    #[arg(long)]
    pub(crate) json: bool,
    /// print the learned guide's data digests in --json
    #[arg(long)]
    pub(crate) data_digest: bool,
    /// perturb tie-breaks deterministically
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) seed: Option<u64>,
    /// stop after N child evaluations
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) evals: Option<Evals>,
    /// seconds between progress lines
    #[arg(long, value_name = "S", allow_hyphen_values = true)]
    pub(crate) progress_seconds: Option<Seconds>,
    /// search threads sharing one table (default: the available cores); 1 repeats exactly
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) threads: Option<Threads>,
    /// write full-state checkpoints here (requires --threads 1)
    #[arg(long, value_name = "PATH")]
    pub(crate) checkpoint: Option<PathBuf>,
    /// resume from a full-state checkpoint here (requires --threads 1)
    #[arg(long, value_name = "PATH")]
    pub(crate) resume: Option<PathBuf>,
    /// seconds between checkpoints while --checkpoint is set
    #[arg(long, value_name = "S", allow_hyphen_values = true)]
    pub(crate) checkpoint_seconds: Option<Seconds>,
}

#[derive(Args)]
pub(crate) struct BenchArgs {
    /// a corpus or JSONL file of cells
    pub(crate) file: PathBuf,
    /// where results are written
    #[arg(long, value_name = "FILE")]
    pub(crate) out: Option<PathBuf>,
    /// the provari binary, or $PROVARI, or `provari`
    #[arg(long, value_name = "PATH")]
    pub(crate) reference: Option<PathBuf>,
    /// a reference budget
    #[arg(long, value_name = "S", allow_hyphen_values = true)]
    pub(crate) seconds: Option<Seconds>,
    /// the reference's memory label
    #[arg(long, value_name = "MB", allow_hyphen_values = true)]
    pub(crate) memory: Option<Megabytes>,
    /// the guide passed to the reference
    #[arg(long, value_name = "NAME")]
    pub(crate) guide: Option<String>,
    /// run each cell N times
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) repeats: Option<Repeats>,
}

#[derive(Args)]
pub(crate) struct CheckArgs {
    /// the proofs to verify
    #[arg(required = true)]
    pub(crate) proofs: Vec<PathBuf>,
    /// checks at a time
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) workers: Option<Workers>,
    /// a per-proof check budget
    #[arg(long, value_name = "S", allow_hyphen_values = true)]
    pub(crate) seconds: Option<Seconds>,
    /// refuse proofs in JSON lines
    #[arg(long)]
    pub(crate) compact_only: bool,
}

#[derive(Args)]
pub(crate) struct LineArgs {
    /// the checked proof to show
    pub(crate) proof: PathBuf,
    /// the moves already played (SAN or UCI, move numbers allowed)
    pub(crate) moves: Vec<String>,
    /// where the proof's tree is written, as PGN
    #[arg(long, value_name = "FILE")]
    pub(crate) pgn: Option<PathBuf>,
    /// where --pgn stops the tree, in attacker moves
    #[arg(long, value_name = "N", allow_hyphen_values = true)]
    pub(crate) until: Option<Until>,
}

#[derive(Args)]
pub(crate) struct DbArgs {
    #[command(subcommand)]
    pub(crate) command: DbCommand,
}

#[derive(Subcommand)]
pub(crate) enum DbCommand {
    /// prints a database's counts, ranges and health
    Stats(DbStatsArgs),
    /// scans every header, frame, checksum and record
    Verify(DbVerifyArgs),
    /// exports a position's proof from the database
    Export(DbExportArgs),
    /// rewrites the database with only its live facts
    Compact(DbCompactArgs),
}

#[derive(Args)]
pub(crate) struct DbStatsArgs {
    /// the proof database file
    pub(crate) path: PathBuf,
    /// print one JSON line
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct DbVerifyArgs {
    /// the proof database file
    pub(crate) path: PathBuf,
    /// print one JSON line
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct DbExportArgs {
    /// the proof database file
    pub(crate) path: PathBuf,
    /// the position to export, as a FEN
    pub(crate) fen: String,
    /// where the proof is written
    #[arg(long, value_name = "FILE")]
    pub(crate) proofs: Option<PathBuf>,
    /// the side the proof wins for (default: the side to move)
    #[arg(long, value_name = "COLOR")]
    pub(crate) attacker: Option<Attacker>,
    /// print one JSON line
    #[arg(long)]
    pub(crate) json: bool,
}

#[derive(Args)]
pub(crate) struct DbCompactArgs {
    /// the proof database file
    pub(crate) path: PathBuf,
    /// print one JSON line
    #[arg(long)]
    pub(crate) json: bool,
}
