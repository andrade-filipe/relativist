//! Configuration and CLI argument definitions (SPEC-07, SPEC-13).
//!
//! All CLI types live here so they can be reused by the config mapping
//! layer and tested independently from `main.rs`.

use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

use crate::error::RelativistError;
use crate::merge::{DispatchMode, GridConfig, StreamingStrategyConfig};
use crate::partition::{ContiguousIdStrategy, PartitionStrategy};
use crate::protocol::NodeConfig;

// ---------------------------------------------------------------------------
// CLI root (SPEC-07 R1-R2, SPEC-13 R43)
// ---------------------------------------------------------------------------

/// Relativist: Distributed Interaction Combinator Reduction Engine.
#[derive(Parser, Debug)]
#[command(name = "relativist", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// Subcommands (SPEC-07 R1, SPEC-13 R43).
///
/// 7 subcommands total: the original 4 from SPEC-07 (`coordinator`,
/// `worker`, `local`, `generate`) plus 3 from SPEC-13 (`reduce`,
/// `inspect`, `compute`).
#[allow(clippy::large_enum_variant)]
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run as coordinator: load a network, partition, distribute to workers, merge results.
    Coordinator(CoordinatorArgs),

    /// Run as worker: connect to a coordinator and reduce assigned partitions.
    Worker(WorkerArgs),

    /// Run in-memory grid simulation (SPEC-07 R18, SPEC-05 run_grid).
    /// Executes the full BSP cycle in-process without TCP.
    Local(LocalArgs),

    /// Run purely local reduction (no distribution, no partitioning).
    /// Calls reduce_all directly on the parsed net.
    Reduce(ReduceArgs),

    /// Inspect an IC net file (print summary statistics).
    Inspect(InspectArgs),

    /// Generate a workload network and save to a file.
    Generate(GenerateArgs),

    /// Encode arithmetic, reduce, decode result (SPEC-14).
    Compute(ComputeArgs),

    /// Run the benchmark suite (SPEC-09).
    Bench(BenchArgs),

    /// Validate benchmark campaign CSV outputs (DATA-COLLECTION-PLAN Section 10).
    Validate(ValidateArgs),

    /// Check for and install the latest release (SPEC-15 R19).
    Update(UpdateArgs),

    /// Generate shell completion scripts (SPEC-15 R20).
    Completions(CompletionsArgs),

    /// List or inspect registered encoders (SPEC-27 v3 R22). Alias:
    /// `codecs` — for terminological symmetry with the `--codec` flag
    /// of the `compute` subcommand (R21 dual-form).
    #[command(alias = "codecs")]
    Encoders(EncodersArgs),

    /// D-017 / TASK-0729: decode a bincode-v2 `.bin` (typically the
    /// reduced net emitted by the coordinator) back into the codec's
    /// JSON representation. Mirrors the post-reduce decode stage of
    /// `compute --codec <name>` for nets that were reduced out-of-process.
    Decode(DecodeArgs),
}

/// Arguments for the `encoders` subcommand (SPEC-27 R22).
#[derive(clap::Args, Debug)]
pub struct EncodersArgs {
    #[command(subcommand)]
    pub action: EncodersAction,
}

/// Actions under `encoders` (SPEC-27 R22).
#[derive(clap::Subcommand, Debug)]
pub enum EncodersAction {
    /// List all registered encoders with their descriptions.
    List,
}

// ---------------------------------------------------------------------------
// Log format (shared across subcommands, SPEC-11 R3)
// ---------------------------------------------------------------------------

/// Log output format.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum LogFormat {
    /// Human-readable text output.
    Text,
    /// Structured JSON output.
    Json,
}

// ---------------------------------------------------------------------------
// SPEC-21 §3.8 A3 — streaming strategy + dispatch mode CLI value enums
// ---------------------------------------------------------------------------

/// CLI value enum for `--streaming-strategy` (SPEC-21 R25).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum StreamingStrategyArg {
    /// Cyclic round-robin assignment.
    #[default]
    #[value(name = "round-robin")]
    RoundRobin,
    /// Fennel balanced partition heuristic (requires `--fennel-alpha`).
    #[value(name = "fennel")]
    Fennel,
}

/// CLI value enum for `--dispatch-mode` (SPEC-21 R34).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum DispatchModeArg {
    /// Automatic selection (default).
    #[default]
    #[value(name = "auto")]
    Auto,
    /// Force push dispatch.
    #[value(name = "push")]
    Push,
    /// Force pull dispatch.
    #[value(name = "pull")]
    Pull,
}

impl From<DispatchModeArg> for DispatchMode {
    fn from(arg: DispatchModeArg) -> Self {
        match arg {
            DispatchModeArg::Auto => DispatchMode::Auto,
            DispatchModeArg::Push => DispatchMode::Push,
            DispatchModeArg::Pull => DispatchMode::Pull,
        }
    }
}

// ---------------------------------------------------------------------------
// Per-subcommand Args structs
// ---------------------------------------------------------------------------

/// Arguments for the `coordinator` subcommand (SPEC-07 R3, SPEC-13 R44).
#[derive(clap::Args, Debug, Default, Clone)]
pub struct CoordinatorArgs {
    /// Number of workers to wait for before starting (must be >= 1).
    #[arg(short = 'w', long, value_parser = clap::value_parser!(u32).range(1..))]
    pub workers: u32,

    /// Socket address to bind to.
    /// Accepts IP:PORT, HOST:PORT, or "tailscale[:PORT]" to auto-resolve
    /// the Tailscale IPv4 address. Default: 127.0.0.1:9000 (SPEC-10 R5).
    #[arg(short = 'b', long, default_value = "127.0.0.1:9000")]
    pub bind: String,

    /// Path to the input network file (.bin, bincode-serialized Net).
    #[arg(short = 'i', long)]
    pub input: PathBuf,

    /// Maximum number of grid rounds. Unlimited if not specified.
    #[arg(long)]
    pub max_rounds: Option<u32>,

    /// Run the grid loop in strict BSP mode (SPEC-05 R30a).
    ///
    /// When enabled, border cascades are not reduced at the coordinator;
    /// the grid loop iterates until Normal Form, forcing rounds > 1 for
    /// nets with cross-partition cascades. Default: false (lenient).
    #[arg(long, default_value_t = false)]
    pub strict_bsp: bool,

    /// Path to write the reduced network (.bin).
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,

    /// Path to write execution metrics (.json or .csv).
    #[arg(short = 'm', long)]
    pub metrics: Option<PathBuf>,

    /// Partitioning strategy.
    #[arg(long, default_value = "round-robin")]
    pub strategy: String,

    /// Log output format (SPEC-11 R3). Default: auto-detect from TTY.
    #[arg(long)]
    pub log_format: Option<LogFormat>,

    /// Authentication token: "auto" to generate, or base64-encoded value (SPEC-10 R9).
    #[arg(long)]
    pub token: Option<String>,

    /// Path to write the generated token (SPEC-10 R12).
    #[arg(long, default_value = "./relativist-token")]
    pub token_file: std::path::PathBuf,

    /// Transport backend: "tcp" or "unix" (SPEC-17 R29).
    #[arg(long, default_value = "tcp")]
    pub transport: String,

    /// Unix domain socket path (only with --transport=unix) (SPEC-17 R30).
    /// Default: ~/.relativist/run/relativist.sock.
    #[arg(long)]
    pub socket_path: Option<PathBuf>,

    /// Disable TCP_NODELAY (enables Nagle's algorithm). TCP_NODELAY is on by default (SPEC-17 R30).
    #[arg(long)]
    pub no_tcp_nodelay: bool,

    /// TCP send buffer size in bytes (SO_SNDBUF) (SPEC-17 R30).
    #[arg(long, default_value_t = 4_194_304)]
    pub send_buffer: usize,

    /// TCP receive buffer size in bytes (SO_RCVBUF) (SPEC-17 R30).
    #[arg(long, default_value_t = 4_194_304)]
    pub recv_buffer: usize,

    /// TCP keepalive idle time in seconds; 0 to disable (SPEC-17 R30).
    #[arg(long, default_value_t = 30)]
    pub keepalive: u64,

    /// LZ4 frame compression threshold in bytes (SPEC-18 R37, item 2.23 §3.3).
    /// Frames whose uncompressed payload is shorter than this value are sent
    /// raw. Use `0` to compress every frame; the maximum `usize` value (passed
    /// as a very large literal) effectively disables compression.
    #[arg(long, default_value_t = 1024)]
    pub compression_threshold: usize,

    /// Enable rkyv zero-copy archive on hot-path messages
    /// (SPEC-18 §3.5 R36/R37, item 2.24). Defaults to `false`. Effective
    /// only when the binary is built with `--features zero-copy`; in
    /// default builds the flag is accepted (so configs are bit-identical
    /// across feature builds) but no FLAG_ARCHIVED is emitted.
    #[arg(long, default_value_t = false)]
    pub use_zero_copy: bool,

    /// Enable the delta-only BSP protocol (stateful workers).
    /// SPEC-19 §3.6 R41. Defaults to `false` (R42 — v1 backwards compatibility).
    /// When `true`, the grid loop dispatches `run_grid_delta` (bundle 2.26-C)
    /// instead of the v1 `run_grid` full-partition loop.
    #[arg(long, default_value_t = false)]
    pub delta_mode: bool,

    /// Enable hybrid coordinator mode (SPEC-20 R34).
    /// When enabled, the coordinator acts as a worker (WorkerId 0).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub hybrid: bool,

    /// Enable dynamic worker departure recovery (SPEC-20 R34).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub elastic_departure: bool,

    /// Explicitly enable retaining partitions on departure (SPEC-20 R34).
    /// Auto-enabled when --elastic-departure is set.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub retain_partitions: bool,

    /// Enable dynamic worker joining (SPEC-20 R34).
    /// Auto-enabled when --hybrid or --elastic-departure is set.
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub elastic_join: bool,

    /// Enable partition checkpointing (SPEC-20 R34).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub checkpoint_partitions: bool,

    /// Initial wait timeout for worker connections in seconds (SPEC-20 R34).
    #[arg(long, default_value_t = 30)]
    pub initial_wait_timeout: u64,

    /// Minimum join window duration in milliseconds (SPEC-20 R34).
    #[arg(long, default_value_t = 50)]
    pub join_window_min_ms: u64,

    /// Maximum join window duration in milliseconds (SPEC-20 R34).
    #[arg(long, default_value_t = 500)]
    pub join_window_max_ms: u64,

    /// Maximum interactions per solo-reducing batch (SPEC-20 R34).
    #[arg(long, default_value_t = 10_000)]
    pub solo_budget: u32,

    // -----------------------------------------------------------------------
    // SPEC-21 §3.8 A3 — streaming generation flags (TASK-0568)
    // -----------------------------------------------------------------------
    /// Streaming chunk size: agents per AgentBatch (SPEC-21 R24).
    /// Use 4294967295 (u32::MAX) to disable streaming and fall back to
    /// SPEC-04 split() directly (R26 short-circuit). Default: 10000.
    /// NOTE: SC-024 — this default will be calibrated after Phase 3 LAN benchmarks.
    #[arg(long, default_value_t = 10_000)]
    pub chunk_size: u32,

    /// Streaming partition strategy (SPEC-21 R25).
    /// `round-robin` (default) or `fennel` (requires --fennel-alpha).
    #[arg(long, value_enum, default_value_t = StreamingStrategyArg::RoundRobin)]
    pub streaming_strategy: StreamingStrategyArg,

    /// Fennel balance factor (only valid with --streaming-strategy=fennel) (SPEC-21 R5).
    #[arg(long, requires = "streaming_strategy")]
    pub fennel_alpha: Option<f32>,

    /// Pull-dispatch mode (SPEC-21 R34): auto | push | pull.
    #[arg(long, value_enum, default_value_t = DispatchModeArg::Auto)]
    pub dispatch_mode: DispatchModeArg,

    /// Maximum number of batches a pending forward-reference may remain
    /// unresolved before the pipeline reports an error (SPEC-21 R37g).
    #[arg(long, default_value_t = 16)]
    pub max_pending_lifetime: u32,

    /// TLS certificate file (PEM), requires --tls-key (SPEC-10 R25). Refused for now: no transport encrypts yet.
    #[cfg(feature = "tls")]
    #[arg(long)]
    pub tls_cert: Option<std::path::PathBuf>,

    /// TLS private key file (PEM), requires --tls-cert (SPEC-10 R25). Refused for now.
    #[cfg(feature = "tls")]
    #[arg(long)]
    pub tls_key: Option<std::path::PathBuf>,

    /// Serve /health, /ready and /metrics over HTTP on this port, at the address
    /// of --bind, while the run lasts (SPEC-11 R20). No port opens without it.
    #[cfg(feature = "metrics")]
    #[arg(long)]
    pub metrics_port: Option<u16>,
}

#[cfg(feature = "tls")]
impl CoordinatorArgs {
    /// Any of the two flags counts, so that a key without its certificate is refused too.
    pub(crate) fn asks_for_tls(&self) -> bool {
        self.tls_cert.is_some() || self.tls_key.is_some()
    }
}

/// Arguments for the `worker` subcommand (SPEC-07 R4, SPEC-13 R45).
#[derive(clap::Args, Debug)]
pub struct WorkerArgs {
    /// Address of the coordinator (HOST:PORT).
    #[arg(short = 'c', long)]
    pub coordinator: String,

    /// Log output format (SPEC-11 R3). Default: auto-detect from TTY.
    #[arg(long)]
    pub log_format: Option<LogFormat>,

    /// Authentication token (base64-encoded) for coordinator auth (SPEC-10 R13).
    #[arg(long, env = "RELATIVIST_TOKEN", hide_env_values = true)]
    pub token: Option<String>,

    /// Run in daemon mode: reconnect to coordinator after each job (SPEC-16 R1).
    #[arg(long, default_value_t = false)]
    pub daemon: bool,

    /// Transport backend: "tcp" or "unix" (SPEC-17 R29).
    #[arg(long, default_value = "tcp")]
    pub transport: String,

    /// Unix domain socket path (only with --transport=unix) (SPEC-17 R30).
    /// Default: ~/.relativist/run/relativist.sock.
    #[arg(long)]
    pub socket_path: Option<PathBuf>,

    /// Disable TCP_NODELAY (enables Nagle's algorithm). TCP_NODELAY is on by default (SPEC-17 R30).
    #[arg(long)]
    pub no_tcp_nodelay: bool,

    /// TCP send buffer size in bytes (SO_SNDBUF) (SPEC-17 R30).
    #[arg(long, default_value_t = 4_194_304)]
    pub send_buffer: usize,

    /// TCP receive buffer size in bytes (SO_RCVBUF) (SPEC-17 R30).
    #[arg(long, default_value_t = 4_194_304)]
    pub recv_buffer: usize,

    /// TCP keepalive idle time in seconds; 0 to disable (SPEC-17 R30).
    #[arg(long, default_value_t = 30)]
    pub keepalive: u64,

    /// LZ4 frame compression threshold in bytes (SPEC-18 R37, item 2.23 §3.3).
    /// Frames whose uncompressed payload is shorter than this value are sent
    /// raw. Use `0` to compress every frame.
    #[arg(long, default_value_t = 1024)]
    pub compression_threshold: usize,

    /// Enable rkyv zero-copy archive on hot-path messages
    /// (SPEC-18 §3.5 R36/R37, item 2.24). Defaults to `false`.
    #[arg(long, default_value_t = false)]
    pub use_zero_copy: bool,

    /// TLS CA certificate file (PEM) for verifying coordinator (SPEC-10 R26). Refused for now.
    #[cfg(feature = "tls")]
    #[arg(long)]
    pub tls_ca: Option<std::path::PathBuf>,
}

/// Arguments for the `local` subcommand (SPEC-07 R5, SPEC-13 R45a).
#[derive(clap::Args, Debug, Default, Clone)]
pub struct LocalArgs {
    /// Number of simulated workers (must be >= 1).
    #[arg(short = 'w', long, value_parser = clap::value_parser!(u32).range(1..))]
    pub workers: u32,

    /// Path to the input network file (.bin).
    #[arg(short = 'i', long)]
    pub input: PathBuf,

    /// Maximum number of grid rounds. Unlimited if not specified.
    #[arg(long)]
    pub max_rounds: Option<u32>,

    /// Run the grid loop in strict BSP mode (SPEC-05 R30a).
    ///
    /// When enabled, border cascades are not reduced at the coordinator;
    /// the grid loop iterates until Normal Form, forcing rounds > 1 for
    /// nets with cross-partition cascades. Default: false (lenient).
    #[arg(long, default_value_t = false)]
    pub strict_bsp: bool,

    /// Enable the delta-only BSP protocol (stateful workers).
    /// SPEC-19 §3.6 R41. Defaults to `false` (R42). See `CoordinatorArgs::delta_mode`.
    #[arg(long, default_value_t = false)]
    pub delta_mode: bool,

    /// Enable hybrid coordinator mode (SPEC-20 R34).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub hybrid: bool,

    /// Enable dynamic worker departure recovery (SPEC-20 R34).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub elastic_departure: bool,

    /// Enable dynamic worker joining (SPEC-20 R34).
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub elastic_join: bool,

    /// Initial wait timeout for worker connections in seconds (SPEC-20 R34).
    #[arg(long, default_value_t = 30)]
    pub initial_wait_timeout: u64,

    /// Maximum interactions per solo-reducing batch (SPEC-20 R34).
    #[arg(long, default_value_t = 10_000)]
    pub solo_budget: u32,

    // SPEC-21 §3.8 A3 — streaming generation flags (TASK-0568)
    /// Streaming chunk size (SPEC-21 R24). Default: 10000.
    #[arg(long, default_value_t = 10_000)]
    pub chunk_size: u32,

    /// Streaming partition strategy: round-robin (default) or fennel (SPEC-21 R25).
    #[arg(long, value_enum, default_value_t = StreamingStrategyArg::RoundRobin)]
    pub streaming_strategy: StreamingStrategyArg,

    /// Fennel balance factor (requires --streaming-strategy=fennel).
    #[arg(long, requires = "streaming_strategy")]
    pub fennel_alpha: Option<f32>,

    /// Pull-dispatch mode: auto | push | pull (SPEC-21 R34).
    #[arg(long, value_enum, default_value_t = DispatchModeArg::Auto)]
    pub dispatch_mode: DispatchModeArg,

    /// Maximum batches a pending forward-reference may remain unresolved (SPEC-21 R37g).
    #[arg(long, default_value_t = 16)]
    pub max_pending_lifetime: u32,

    /// Path to write the reduced network (.bin).
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,

    /// Path to write execution metrics (.json or .csv).
    #[arg(short = 'm', long)]
    pub metrics: Option<PathBuf>,

    /// Partitioning strategy.
    #[arg(long, default_value = "round-robin")]
    pub strategy: String,

    /// Log output format (SPEC-11 R3). Default: auto-detect from TTY.
    #[arg(long)]
    pub log_format: Option<LogFormat>,
}

/// Arguments for the `reduce` subcommand (SPEC-13 R46).
///
/// Purely local reduction: calls reduce_all directly, no partitioning.
#[derive(clap::Args, Debug)]
pub struct ReduceArgs {
    /// Path to the input network file.
    #[arg(short = 'i', long)]
    pub input: PathBuf,

    /// Path to write the reduced network.
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,
}

/// Arguments for the `inspect` subcommand (SPEC-13 R47).
#[derive(clap::Args, Debug)]
pub struct InspectArgs {
    /// Path to the IC net file to inspect.
    #[arg(short = 'i', long)]
    pub input: PathBuf,
}

/// Arguments for the `generate` subcommand (SPEC-07 R8, SPEC-12 R33).
///
/// CLI arguments for the `generate` subcommand (SPEC-07 R8, SPEC-12 R35-R42a).
#[derive(clap::Args, Debug)]
pub struct GenerateArgs {
    /// Example network to generate.
    #[arg(value_enum)]
    pub example: crate::io::generators::ExampleNet,

    /// Problem size (number of pairs, depth, or items depending on the benchmark).
    #[arg(short = 'n', long)]
    pub size: u32,

    /// Output path for the generated network (.bin or .ic).
    #[arg(short = 'o', long)]
    pub output: PathBuf,
}

/// Supported arithmetic operations for the compute subcommand (SPEC-14 R22).
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ArithmeticOp {
    /// Addition: a + b
    Add,
    /// Multiplication: a * b
    Mul,
    /// Exponentiation: a ^ b
    Exp,
}

/// Arguments for the `compute` subcommand (SPEC-14 R22-R25, SPEC-27 v3 R21).
///
/// Three mutually-exclusive invocation modes:
/// - **Legacy:** positional `<op> <a> <b>` (Church arithmetic, SPEC-14).
/// - **Registry via --encoder:** `--encoder <name> --input <json>`
///   (SPEC-27 v3 R21).
/// - **Registry via --codec:** `--codec <name> --input <json>`
///   (alternate spelling — same registry entry; SPEC-27 v3 R21 dual-form).
///
/// `--encoder` and `--codec` are MUTUALLY EXCLUSIVE via clap's
/// `conflicts_with` (NOT `aliases(...)` — the alias pattern silently
/// keeps the last value, which Round 1 SC-008 rejected). Both flags
/// appear separately in `--help`. The application logic coalesces the
/// two `Option<String>` fields into a single codec name via
/// `args.encoder.or(args.codec)`.
#[derive(clap::Args, Debug)]
pub struct ComputeArgs {
    /// Arithmetic operation (legacy SPEC-14 path). Required when
    /// --encoder/--codec is omitted.
    #[arg(value_enum)]
    pub operation: Option<ArithmeticOp>,

    /// First operand (legacy SPEC-14 path).
    pub a: Option<u64>,

    /// Second operand (legacy SPEC-14 path).
    pub b: Option<u64>,

    /// Encoder name from the registry (e.g., "horner", "church_add").
    /// SPEC-27 v3 R21. Mutually exclusive with --codec.
    #[arg(long, value_name = "NAME", conflicts_with = "codec")]
    pub encoder: Option<String>,

    /// Alternate spelling of --encoder; same registry entry, mutually
    /// exclusive. SPEC-27 v3 R21 dual-form (closure of SC-008).
    #[arg(long, value_name = "NAME", conflicts_with = "encoder")]
    pub codec: Option<String>,

    /// Encoder input as a JSON string. Required when --encoder/--codec
    /// is set. SPEC-27 v3 R21.
    #[arg(long)]
    pub input: Option<String>,

    /// Number of workers for distributed reduction (must be >= 1 if specified).
    /// If omitted, reduces locally via reduce_all.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub workers: Option<u32>,

    /// Path to write the reduced net file.
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,

    /// Path to write metrics JSON.
    #[arg(short = 'm', long)]
    pub metrics: Option<PathBuf>,

    /// D-017 / TASK-0728: stop after encode; write the un-reduced net to
    /// `--output`. Requires `--output`. Compatible with `--encoder` /
    /// `--codec`; the runtime dispatcher rejects it when combined with the
    /// legacy positional `compute <op> <a> <b>` path (no encoder to invoke).
    #[arg(long, requires = "output")]
    pub encode_only: bool,
}

/// Arguments for the `decode` subcommand (D-017 / TASK-0729; SPEC-27 v3
/// R14'/R15'/R16'/R21).
///
/// Loads a bincode-v2 `.bin` file (typically the reduced net written by
/// a coordinator), runs the named codec's decoder, and emits the result
/// as JSON. If the net has `root = None` (HornerCodec composes via
/// `wire_*_into`, leaving the result wire on `FreePort(0)`), the handler
/// invokes `discover_root` automatically — mirroring the contract from
/// `run_compute_with_encoder` (commands.rs post-reduce branch).
#[derive(clap::Args, Debug)]
pub struct DecodeArgs {
    /// Codec name from the registry (e.g., "horner").
    /// Mutually exclusive with `--encoder` (SPEC-27 R21 dual-form).
    #[arg(long, value_name = "NAME", conflicts_with = "encoder")]
    pub codec: Option<String>,

    /// Alias of `--codec` (SPEC-27 R21 dual-form). Mutually exclusive
    /// with `--codec`.
    #[arg(long, value_name = "NAME", conflicts_with = "codec")]
    pub encoder: Option<String>,

    /// Path to a bincode-v2 `.bin` (typically the reduced net output of
    /// a coordinator over the bind-mounted volume).
    #[arg(short = 'i', long)]
    pub input: PathBuf,

    /// Optional path to write the JSON result. If absent, prints to stdout.
    #[arg(short = 'o', long)]
    pub output: Option<PathBuf>,
}

// ---------------------------------------------------------------------------
// Bench subcommand (SPEC-09 R1, R6)
// ---------------------------------------------------------------------------

/// CLI arguments for the `bench` subcommand (SPEC-09 R6).
#[derive(clap::Args, Debug)]
pub struct BenchArgs {
    /// Which benchmark to execute (all if omitted).
    #[arg(long, value_delimiter = ',')]
    pub benchmark: Option<Vec<String>>,

    /// Problem sizes (overrides per-benchmark defaults).
    #[arg(long, value_delimiter = ',')]
    pub sizes: Option<Vec<u32>>,

    /// Worker counts to test.
    #[arg(long, value_delimiter = ',', default_value = "1,2,4,8")]
    pub workers: Vec<u32>,

    /// Execution mode.
    #[arg(long, default_value = "local")]
    pub mode: String,

    /// Warmup runs (discarded).
    #[arg(long, default_value_t = 2)]
    pub warmup: u32,

    /// Timed repetitions.
    #[arg(long, default_value_t = 5)]
    pub repetitions: u32,

    /// Path for detail CSV output.
    #[arg(long)]
    pub csv_detail: Option<PathBuf>,

    /// Path for rounds CSV output.
    #[arg(long)]
    pub csv_rounds: Option<PathBuf>,

    /// Path for summary CSV output.
    #[arg(long)]
    pub csv_summary: Option<PathBuf>,

    /// SPEC-09 §3.4.5 (D-011 Phase D-3, TASK-0607). Path for the
    /// `sparse_construction_memory.csv` sub-CSV writer.
    ///
    /// When set AND `--representation sparse`, the bench harness ALSO performs
    /// a paired dense construction for the same `(benchmark, size)` so the
    /// emitted rows include a populated `ratio_to_dense` column. When set
    /// but `--representation dense`, only a single dense row is emitted (with
    /// `ratio_to_dense = 1.0`). When omitted, no sub-CSV is produced.
    ///
    /// The existing `--csv-detail` / `--csv-rounds` / `--csv-summary` outputs
    /// are unchanged regardless of whether this flag is set (additive change).
    #[arg(long)]
    pub csv_sparse: Option<PathBuf>,

    /// Grid loop round limit.
    #[arg(long)]
    pub max_rounds: Option<u32>,

    /// Run the grid loop in strict BSP mode (SPEC-05 R30a).
    ///
    /// When enabled, border cascades are not reduced at the coordinator;
    /// the grid loop iterates until Normal Form, forcing rounds > 1 for
    /// nets with cross-partition cascades. Default: false (lenient).
    #[arg(long, default_value_t = false)]
    pub strict_bsp: bool,

    /// Skip full graph isomorphism (G1) in favor of a fast symbol-count check.
    ///
    /// When the distributed result has > ~5000 non-empty agents, the O(N!)
    /// backtracking in `nets_isomorphic` becomes intractable (see
    /// `PHASE1-FINDINGS.md` L3). This flag switches every benchmark's
    /// `verify()` to `nets_match_counts`, a necessary-but-not-sufficient
    /// check. Results are marked "G1 weak" in the CSV.
    #[arg(long, default_value_t = false)]
    pub skip_g1: bool,

    // -----------------------------------------------------------------------
    // Tier 3 (D-011 Phase C-3, TASK-0603) — bench harness streaming /
    // recycling / representation knobs. Defaults preserve the eager-path
    // status quo so existing bench scripts remain valid (additive change).
    // -----------------------------------------------------------------------
    /// SPEC-09 R18a / SPEC-21 §3.8 A3 — streaming chunk size. When omitted
    /// the bench harness takes the eager path (status quo); when set, the
    /// harness routes through `merge::generate_and_partition_chunked_with_chunk_size_and_lifetime`
    /// (path selection lands in TASK-0604).
    #[arg(long)]
    pub chunk_size: Option<u32>,

    /// SPEC-21 R37g — pending-store memory bound. Defaults to 16, matching
    /// the coordinator `GridConfig::default()` value.
    #[arg(long, default_value_t = 16)]
    pub max_pending_lifetime: u32,

    /// SPEC-22 R10b — recycling policy under streaming + delta. Default:
    /// `disable-under-delta` (safe — preserves v1 semantics).
    #[arg(long, value_enum, default_value_t = crate::bench::RecyclePolicy::DisableUnderDelta)]
    pub recycle_policy: crate::bench::RecyclePolicy,

    /// SPEC-22 R12 — net representation during construction. Default:
    /// `dense` (v1 status quo). Selecting `sparse` requires a workload
    /// whose generator supports the sparse path (TASK-0606).
    #[arg(long, value_enum, default_value_t = crate::bench::NetRepresentation::Dense)]
    pub representation: crate::bench::NetRepresentation,

    // -----------------------------------------------------------------------
    // D-014 Stress-Curve campaign flags (TASK-0702)
    // -----------------------------------------------------------------------
    /// D-014 — select a named campaign descriptor instead of the default
    /// matrix runner. When set, `--workload`, `--env`, `--workers`, `--reps`,
    /// `--n-seq` are consumed by the descriptor. Default: none (existing
    /// matrix path runs as before).
    #[arg(long, value_enum)]
    pub campaign: Option<CampaignKind>,

    /// D-014 stress-curve workload selector. Required when
    /// `--campaign stress-curve` is set; ignored otherwise.
    #[arg(long, value_enum)]
    pub workload: Option<StressWorkloadArg>,

    /// D-014 stress-curve environment. Required when
    /// `--campaign stress-curve` is set; ignored otherwise.
    /// `in-process` runs reps in the current process; `docker-tcp` is
    /// rejected at the in-Rust path (the bash orchestrator drives it).
    #[arg(long, value_enum)]
    pub env: Option<StressEnvArg>,

    /// D-014 stress-curve N override (comma-separated). When omitted, the
    /// canonical 11-point sweep is used. Required by the bash orchestrator
    /// (TASK-0704) which feeds one N per child invocation.
    #[arg(long, value_delimiter = ',')]
    pub n_seq: Option<Vec<usize>>,

    /// D-014 stress-curve repetition count per N. Default: 1.
    #[arg(long, default_value_t = 1)]
    pub reps: u32,
}

/// D-014 campaign-kind enumeration for the `--campaign` flag (TASK-0702).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub enum CampaignKind {
    /// D-014 stress-curve campaign — `MemoryProbe` + `StopRule` driven
    /// per-rep child process loop with the canonical N sweep.
    StressCurve,
}

/// D-014 stress-curve workload value-enum mirror of
/// [`crate::bench::suite::StressWorkload`] for clap parsing (TASK-0702).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "snake_case")]
pub enum StressWorkloadArg {
    EpAnnihilation,
    DualTree,
    CondupExpansion,
}

impl StressWorkloadArg {
    pub fn into_workload(self) -> crate::bench::suite::StressWorkload {
        match self {
            Self::EpAnnihilation => crate::bench::suite::StressWorkload::EpAnnihilation,
            Self::DualTree => crate::bench::suite::StressWorkload::DualTree,
            Self::CondupExpansion => crate::bench::suite::StressWorkload::CondupExpansion,
        }
    }
}

/// D-014 stress-curve env value-enum mirror of
/// [`crate::bench::suite::Env`] for clap parsing (TASK-0702).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[clap(rename_all = "kebab-case")]
pub enum StressEnvArg {
    InProcess,
    DockerTcp,
}

impl StressEnvArg {
    pub fn into_env(self) -> crate::bench::suite::Env {
        match self {
            Self::InProcess => crate::bench::suite::Env::InProcess,
            Self::DockerTcp => crate::bench::suite::Env::DockerTcp,
        }
    }
}

impl BenchArgs {
    /// SPEC-09 R6 — populate the four Tier 3 fields of
    /// [`crate::bench::BenchmarkSuiteConfig`] from this CLI struct.
    /// Returned values are 1:1 with the parsed flags (no defaulting / no
    /// translation); the caller is responsible for filling the
    /// non-Tier-3 fields (existing pattern in `commands::run_bench`).
    pub fn tier3_into_suite_config(
        &self,
    ) -> (
        Option<u32>,
        u32,
        crate::bench::RecyclePolicy,
        crate::bench::NetRepresentation,
    ) {
        (
            self.chunk_size,
            self.max_pending_lifetime,
            self.recycle_policy,
            self.representation,
        )
    }
}

/// CLI arguments for the `validate` subcommand (DATA-COLLECTION-PLAN Section 10).
#[derive(clap::Args, Debug)]
pub struct ValidateArgs {
    /// Path to the detail CSV file.
    #[arg(long, default_value = "results/detail.csv")]
    pub detail: PathBuf,

    /// Path to the summary CSV file.
    #[arg(long, default_value = "results/summary.csv")]
    pub summary: PathBuf,

    /// Path to the rounds CSV file.
    #[arg(long, default_value = "results/rounds.csv")]
    pub rounds: PathBuf,
}

/// Arguments for the `update` subcommand (SPEC-15 R19).
#[derive(clap::Args, Debug)]
pub struct UpdateArgs {
    /// Only check for a new version without installing.
    #[arg(long)]
    pub check: bool,
}

/// Shell type for completion generation (SPEC-15 R20).
#[derive(Debug, Clone, ValueEnum)]
pub enum ShellType {
    Bash,
    Zsh,
    Fish,
    #[value(name = "powershell")]
    PowerShell,
}

/// Arguments for the `completions` subcommand (SPEC-15 R20).
#[derive(clap::Args, Debug)]
pub struct CompletionsArgs {
    /// Shell to generate completions for.
    pub shell: ShellType,
}

// ---------------------------------------------------------------------------
// SPEC-21 §3.8 A3 — CLI streaming-strategy helper
// ---------------------------------------------------------------------------

/// Convert CLI streaming strategy arg + optional alpha to `StreamingStrategyConfig`.
///
/// When `StreamingStrategyArg::Fennel` is given but `fennel_alpha` is `None`,
/// the default Fennel alpha of `1.0` is used (documented in `--help`).
fn args_to_streaming_strategy(
    arg: StreamingStrategyArg,
    fennel_alpha: Option<f32>,
) -> StreamingStrategyConfig {
    match arg {
        StreamingStrategyArg::RoundRobin => StreamingStrategyConfig::RoundRobin,
        StreamingStrategyArg::Fennel => StreamingStrategyConfig::Fennel {
            alpha: fennel_alpha.unwrap_or(1.0),
        },
    }
}

// ---------------------------------------------------------------------------
// CLI-to-config mapping (TASK-0102, SPEC-07 R10-R12)
// ---------------------------------------------------------------------------

/// Build GridConfig from coordinator CLI arguments.
///
/// Applies SPEC-19 R43 normalization via [`GridConfig::normalize`]: if
/// `--delta-mode` is set, `coordinator_free_rounds` is auto-enabled
/// (TASK-0397, DC-0397-B). Programmatic constructors that do not route
/// through this function are responsible for calling `.normalize()` if
/// they want R43 enforcement.
pub fn build_grid_config(args: &CoordinatorArgs) -> GridConfig {
    GridConfig {
        num_workers: args.workers,
        max_rounds: args.max_rounds,
        strict_bsp: args.strict_bsp,
        delta_mode: args.delta_mode,
        hybrid_coordinator: args.hybrid,
        elastic_departure: args.elastic_departure,
        retain_partitions: args.retain_partitions,
        elastic_join: args.elastic_join,
        checkpoint_partitions: args.checkpoint_partitions,
        coordinator_free_rounds: false, // Normalizer will handle auto-enabling if delta_mode is true
        initial_wait_timeout: std::time::Duration::from_secs(args.initial_wait_timeout),
        join_window_min: std::time::Duration::from_millis(args.join_window_min_ms),
        join_window_max: std::time::Duration::from_millis(args.join_window_max_ms),
        solo_budget: args.solo_budget,
        // SPEC-22 R10b: default to Strategy A (conservative).
        recycle_under_delta: crate::net::core::RecyclePolicy::DisableUnderDelta,
        // SPEC-21 §3.8 A3: streaming fields wired from CLI (TASK-0568).
        chunk_size: args.chunk_size,
        streaming_strategy: args_to_streaming_strategy(args.streaming_strategy, args.fennel_alpha),
        dispatch_mode: DispatchMode::from(args.dispatch_mode),
        max_pending_lifetime: args.max_pending_lifetime,
    }
    .normalize()
}

/// Build GridConfig from local mode CLI arguments.
///
/// See [`build_grid_config`] for SPEC-19 R43 normalization semantics.
pub fn build_grid_config_from_local(args: &LocalArgs) -> GridConfig {
    GridConfig {
        num_workers: args.workers,
        max_rounds: args.max_rounds,
        strict_bsp: args.strict_bsp,
        delta_mode: args.delta_mode,
        hybrid_coordinator: args.hybrid,
        elastic_departure: args.elastic_departure,
        elastic_join: args.elastic_join,
        initial_wait_timeout: std::time::Duration::from_secs(args.initial_wait_timeout),
        solo_budget: args.solo_budget,
        chunk_size: args.chunk_size,
        streaming_strategy: args_to_streaming_strategy(args.streaming_strategy, args.fennel_alpha),
        dispatch_mode: DispatchMode::from(args.dispatch_mode),
        max_pending_lifetime: args.max_pending_lifetime,
        ..GridConfig::default()
    }
    .normalize()
}

/// Build TransportConfig from CLI transport flags (SPEC-17 R29-R32 + SPEC-18 R37 + SPEC-18 §3.5 R36/R37).
#[allow(clippy::too_many_arguments)]
fn build_transport_config(
    backend_str: &str,
    socket_path: Option<PathBuf>,
    no_tcp_nodelay: bool,
    send_buffer: usize,
    recv_buffer: usize,
    keepalive: u64,
    compression_threshold: usize,
    use_zero_copy: bool,
) -> Result<crate::protocol::config::TransportConfig, RelativistError> {
    use crate::protocol::config::{TransportBackend, TransportConfig};

    let backend = match backend_str {
        "tcp" => TransportBackend::Tcp,
        "unix" => {
            #[cfg(not(unix))]
            return Err(RelativistError::Config(
                "--transport=unix is not supported on this platform (SPEC-17 R31)".to_string(),
            ));
            #[cfg(unix)]
            TransportBackend::Unix
        }
        other => {
            return Err(RelativistError::Config(format!(
                "unknown transport backend '{}' (supported: tcp, unix)",
                other
            )));
        }
    };

    // R32: --socket-path without --transport=unix → warning
    if socket_path.is_some() && backend != TransportBackend::Unix {
        tracing::warn!("--socket-path is ignored when --transport is not 'unix' (SPEC-17 R32)");
    }

    let keepalive_idle = if keepalive == 0 {
        None
    } else {
        Some(std::time::Duration::from_secs(keepalive))
    };

    Ok(TransportConfig {
        backend,
        tcp_nodelay: !no_tcp_nodelay,
        send_buffer_bytes: Some(send_buffer),
        recv_buffer_bytes: Some(recv_buffer),
        keepalive_idle,
        unix_socket_path: socket_path,
        compression_threshold,
        use_zero_copy,
        ..TransportConfig::default()
    })
}

/// Build NodeConfig for coordinator mode (SPEC-07 R11-R12).
///
/// Resolves the bind address, supporting "tailscale[:PORT]" shorthand.
pub fn build_node_config_coordinator(
    args: &CoordinatorArgs,
) -> Result<NodeConfig, RelativistError> {
    let bind = resolve_bind_address(&args.bind)?;
    let transport = build_transport_config(
        &args.transport,
        args.socket_path.clone(),
        args.no_tcp_nodelay,
        args.send_buffer,
        args.recv_buffer,
        args.keepalive,
        args.compression_threshold,
        args.use_zero_copy,
    )?;
    Ok(NodeConfig {
        bind,
        num_workers: args.workers,
        transport,
        ..NodeConfig::default()
    })
}

/// Build NodeConfig for worker mode, parsing the coordinator address.
///
/// Accepts both IP:PORT (e.g. "192.168.1.100:9000") and HOST:PORT
/// (e.g. "coordinator:9000") formats per SPEC-07 R4.
pub fn build_node_config_worker(args: &WorkerArgs) -> Result<NodeConfig, RelativistError> {
    // Try direct SocketAddr parse first (IP:PORT), then fall back to DNS resolution.
    let addr: SocketAddr = args
        .coordinator
        .parse()
        .or_else(|_| {
            use std::net::ToSocketAddrs;
            args.coordinator
                .to_socket_addrs()
                .map_err(|e| e.to_string())
                .and_then(|mut addrs| addrs.next().ok_or_else(|| "no addresses found".into()))
        })
        .map_err(|e| {
            RelativistError::Config(format!(
                "invalid coordinator address '{}': {}",
                args.coordinator, e
            ))
        })?;
    let transport = build_transport_config(
        &args.transport,
        args.socket_path.clone(),
        args.no_tcp_nodelay,
        args.send_buffer,
        args.recv_buffer,
        args.keepalive,
        args.compression_threshold,
        args.use_zero_copy,
    )?;
    Ok(NodeConfig {
        bind: addr,
        num_workers: 0,
        transport,
        ..NodeConfig::default()
    })
}

/// Resolve the bind address, supporting "tailscale[:PORT]" shorthand.
///
/// When the host part is "tailscale", queries the Tailscale daemon for
/// the machine's IPv4 address via `tailscale ip -4`.
pub fn resolve_bind_address(bind: &str) -> Result<SocketAddr, RelativistError> {
    // Check for "tailscale:PORT" prefix
    if let Some(port_str) = bind.strip_prefix("tailscale:") {
        let port: u16 = port_str
            .parse()
            .map_err(|e| RelativistError::Config(format!("invalid port in '{}': {}", bind, e)))?;
        let ip = query_tailscale_ip()?;
        return Ok(SocketAddr::new(ip, port));
    }
    // Check for bare "tailscale" (default port 9000)
    if bind == "tailscale" {
        let ip = query_tailscale_ip()?;
        return Ok(SocketAddr::new(ip, 9000));
    }

    // Standard: try SocketAddr parse, then DNS resolution
    bind.parse()
        .or_else(|_| {
            use std::net::ToSocketAddrs;
            bind.to_socket_addrs()
                .map_err(|e| e.to_string())
                .and_then(|mut a| a.next().ok_or_else(|| "no addresses found".into()))
        })
        .map_err(|e| RelativistError::Config(format!("invalid bind address '{}': {}", bind, e)))
}

/// Query the Tailscale daemon for this machine's IPv4 address.
fn query_tailscale_ip() -> Result<std::net::IpAddr, RelativistError> {
    let output = std::process::Command::new("tailscale")
        .args(["ip", "-4"])
        .output()
        .map_err(|e| {
            RelativistError::Config(format!(
                "failed to run 'tailscale ip -4': {}. Is Tailscale installed?",
                e
            ))
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(RelativistError::Config(format!(
            "'tailscale ip -4' failed: {}. Is Tailscale running?",
            stderr.trim()
        )));
    }
    let ip_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
    ip_str.parse().map_err(|e| {
        RelativistError::Config(format!("invalid IP from Tailscale '{}': {}", ip_str, e))
    })
}

/// Map strategy name to a PartitionStrategy implementation (SPEC-07 R12).
///
/// Only "round-robin" is supported in v1 (maps to ContiguousIdStrategy).
pub fn parse_strategy(name: &str) -> Result<Box<dyn PartitionStrategy>, RelativistError> {
    match name {
        "round-robin" => Ok(Box::new(ContiguousIdStrategy)),
        other => Err(RelativistError::Config(format!(
            "unknown partitioning strategy '{}' (supported: round-robin)",
            other
        ))),
    }
}

// ---------------------------------------------------------------------------
// Tests (TASK-0100, TASK-0102)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_coordinator_minimal() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.workers, 4);
                assert_eq!(args.bind, "127.0.0.1:9000");
                assert_eq!(args.input, PathBuf::from("input.bin"));
                assert_eq!(args.max_rounds, None);
                assert_eq!(args.strategy, "round-robin");
            }
            _ => panic!("expected Coordinator"),
        }
    }

    #[test]
    fn test_parse_coordinator_explicit_bind() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "-w",
            "4",
            "-b",
            "0.0.0.0:8080",
            "-i",
            "input.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.bind, "0.0.0.0:8080");
            }
            _ => panic!("expected Coordinator"),
        }
    }

    #[test]
    fn test_parse_worker() {
        let cli = Cli::try_parse_from(["relativist", "worker", "--coordinator", "127.0.0.1:9000"])
            .unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert_eq!(args.coordinator, "127.0.0.1:9000");
            }
            _ => panic!("expected Worker"),
        }
    }

    /// SPEC-10 R13. It reads the definition of the flag, because setting a
    /// variable here would change it for the tests that run in parallel.
    #[test]
    fn worker_token_comes_from_the_environment_without_showing_it() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let worker = cli.find_subcommand("worker").unwrap();
        let token = worker
            .get_arguments()
            .find(|arg| arg.get_id() == "token")
            .unwrap();
        assert_eq!(token.get_env(), Some("RELATIVIST_TOKEN".as_ref()));
        assert!(token.is_hide_env_values_set());
    }

    #[test]
    fn test_parse_worker_short() {
        let cli = Cli::try_parse_from(["relativist", "worker", "-c", "192.168.1.1:9000"]).unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert_eq!(args.coordinator, "192.168.1.1:9000");
            }
            _ => panic!("expected Worker"),
        }
    }

    #[test]
    fn test_parse_worker_daemon() {
        let cli = Cli::try_parse_from(["relativist", "worker", "-c", "127.0.0.1:9000", "--daemon"])
            .unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert!(args.daemon);
            }
            _ => panic!("expected Worker"),
        }
    }

    #[test]
    fn test_parse_worker_no_daemon() {
        let cli = Cli::try_parse_from(["relativist", "worker", "-c", "127.0.0.1:9000"]).unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert!(!args.daemon);
            }
            _ => panic!("expected Worker"),
        }
    }

    #[test]
    fn test_parse_local_defaults() {
        let cli = Cli::try_parse_from([
            "relativist",
            "local",
            "--workers",
            "2",
            "--input",
            "test.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Local(args) => {
                assert_eq!(args.workers, 2);
                assert_eq!(args.input, PathBuf::from("test.bin"));
                assert_eq!(args.strategy, "round-robin");
                assert!(args.max_rounds.is_none());
            }
            _ => panic!("expected Local"),
        }
    }

    #[test]
    fn test_parse_reduce() {
        let cli = Cli::try_parse_from(["relativist", "reduce", "-i", "net.bin"]).unwrap();
        match cli.command {
            Command::Reduce(args) => {
                assert_eq!(args.input, PathBuf::from("net.bin"));
                assert!(args.output.is_none());
            }
            _ => panic!("expected Reduce"),
        }
    }

    #[test]
    fn test_parse_inspect() {
        let cli = Cli::try_parse_from(["relativist", "inspect", "-i", "net.bin"]).unwrap();
        match cli.command {
            Command::Inspect(args) => {
                assert_eq!(args.input, PathBuf::from("net.bin"));
            }
            _ => panic!("expected Inspect"),
        }
    }

    #[test]
    fn test_parse_generate() {
        let cli = Cli::try_parse_from([
            "relativist",
            "generate",
            "dual-tree",
            "-n",
            "1000",
            "-o",
            "out.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Generate(args) => {
                assert_eq!(args.example, crate::io::generators::ExampleNet::DualTree);
                assert_eq!(args.size, 1000);
                assert_eq!(args.output, PathBuf::from("out.bin"));
            }
            _ => panic!("expected Generate"),
        }
    }

    #[test]
    fn test_parse_compute() {
        let cli = Cli::try_parse_from(["relativist", "compute", "add", "3", "5"]).unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert!(matches!(args.operation, Some(ArithmeticOp::Add)));
                assert_eq!(args.a, Some(3));
                assert_eq!(args.b, Some(5));
                assert!(args.encoder.is_none());
                assert!(args.input.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    // SPEC-27 R21: --encoder + --input parses without positional args.
    #[test]
    fn test_parse_compute_encoder_flag() {
        let cli = Cli::try_parse_from([
            "relativist",
            "compute",
            "--encoder",
            "lambda",
            "--input",
            r#"{"term":"λx. x"}"#,
        ])
        .unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert_eq!(args.encoder.as_deref(), Some("lambda"));
                assert!(args.input.is_some());
                assert!(args.operation.is_none());
                assert!(args.a.is_none());
                assert!(args.b.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    // SPEC-27 v3 R21: `--input` without `--encoder`/`--codec` parses
    // successfully (the v3 dual-form flag dropped clap's `requires =
    // "encoder"` because either of two flags can satisfy the dependency).
    // Runtime dispatch in `run_compute_command` is responsible for
    // rejecting the orphan `--input` case.
    #[test]
    fn test_parse_compute_input_without_encoder_parses_runtime_rejects() {
        let cli = Cli::try_parse_from(["relativist", "compute", "--input", "{}"]).unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert!(args.encoder.is_none());
                assert!(args.codec.is_none());
                assert_eq!(args.input.as_deref(), Some("{}"));
            }
            _ => panic!("expected Compute"),
        }
    }

    // SPEC-27 R22: encoders list parses.
    #[test]
    fn test_parse_encoders_list() {
        let cli = Cli::try_parse_from(["relativist", "encoders", "list"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Encoders(EncodersArgs {
                action: EncodersAction::List
            })
        ));
    }

    // SPEC-27 R22: encoders without action fails (clap requires subcommand).
    #[test]
    fn test_parse_encoders_no_action_fails() {
        let res = Cli::try_parse_from(["relativist", "encoders"]);
        assert!(res.is_err());
    }

    // --- TASK-0718 / SPEC-27 v3 R22 (codecs list alias) ---

    // UT-0718-01 / T21 alias: `codecs list` parses as the same Encoders
    // variant (single handler).
    #[test]
    fn cli_codecs_list_alias_parses_as_encoders_list() {
        let cli = Cli::try_parse_from(["relativist", "codecs", "list"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Encoders(EncodersArgs {
                action: EncodersAction::List,
            })
        ));
    }

    // UT-0718-02: `encoders list` and `codecs list` both produce the same
    // command tree.
    #[test]
    fn cli_encoders_and_codecs_list_command_equivalent() {
        let cli_e = Cli::try_parse_from(["relativist", "encoders", "list"]).unwrap();
        let cli_c = Cli::try_parse_from(["relativist", "codecs", "list"]).unwrap();
        // Both parse to the same Encoders variant.
        assert!(matches!(
            cli_e.command,
            Command::Encoders(EncodersArgs {
                action: EncodersAction::List
            })
        ));
        assert!(matches!(
            cli_c.command,
            Command::Encoders(EncodersArgs {
                action: EncodersAction::List
            })
        ));
    }

    // QA: --encoder without --input parses (clap doesn't enforce the reverse
    // direction); runtime check in run_compute_command must catch this.
    #[test]
    fn test_parse_compute_encoder_without_input_parses() {
        let cli = Cli::try_parse_from(["relativist", "compute", "--encoder", "lambda"]).unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert_eq!(args.encoder.as_deref(), Some("lambda"));
                assert!(args.input.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    // QA: empty positional/flags is rejected at parse time (no defaults).
    #[test]
    fn test_parse_compute_no_args_parses_but_runtime_rejects() {
        // Note: clap accepts zero args because all are Optional; runtime
        // dispatch (run_compute_command) is responsible for rejecting.
        let cli = Cli::try_parse_from(["relativist", "compute"]).unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert!(args.operation.is_none());
                assert!(args.encoder.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    #[test]
    fn test_no_subcommand_fails() {
        let result = Cli::try_parse_from(["relativist"]);
        assert!(result.is_err());
    }

    // --- TASK-0717 / SPEC-27 v3 R21 (dual-form flag with conflicts_with) ---

    // UT-0717-01 / T17: legacy positional `compute add 3 5` parses with
    // encoder/codec/input all None.
    #[test]
    fn cli_legacy_positional_compute_add_3_5_unchanged() {
        let cli = Cli::parse_from(["relativist", "compute", "add", "3", "5"]);
        match cli.command {
            Command::Compute(args) => {
                assert!(matches!(args.operation, Some(ArithmeticOp::Add)));
                assert_eq!(args.a, Some(3));
                assert_eq!(args.b, Some(5));
                assert!(args.encoder.is_none());
                assert!(args.codec.is_none());
                assert!(args.input.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    // UT-0717-02 / T18: --encoder horner --input <json> parses, encoder
    // populated, codec none.
    #[test]
    fn cli_encoder_flag_horner_input_json() {
        let cli = Cli::parse_from([
            "relativist",
            "compute",
            "--encoder",
            "horner",
            "--input",
            r#"{"coeffs":[3,2,5,1],"x":2}"#,
        ]);
        match cli.command {
            Command::Compute(args) => {
                assert_eq!(args.encoder.as_deref(), Some("horner"));
                assert!(args.codec.is_none());
                assert_eq!(args.input.as_deref(), Some(r#"{"coeffs":[3,2,5,1],"x":2}"#));
            }
            _ => panic!("expected Compute"),
        }
    }

    // UT-0717-03 / T19: --codec horner --input <json> parses identically
    // to --encoder. Coalescing via `args.encoder.or(args.codec)` yields
    // the same effective name.
    #[test]
    fn cli_codec_flag_horner_input_json_identical_to_encoder() {
        let cli_a = Cli::parse_from([
            "relativist",
            "compute",
            "--encoder",
            "horner",
            "--input",
            r#"{"coeffs":[1,1],"x":3}"#,
        ]);
        let cli_b = Cli::parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,1],"x":3}"#,
        ]);

        let coalesced = |c: Cli| match c.command {
            Command::Compute(args) => args.encoder.or(args.codec),
            _ => panic!("expected Compute"),
        };
        assert_eq!(coalesced(cli_a), Some("horner".to_string()));
        assert_eq!(coalesced(cli_b), Some("horner".to_string()));
    }

    // UT-0717-04 / T20 (SC-008): --encoder + --codec => clap conflict
    // error with ErrorKind::ArgumentConflict; error message mentions
    // both flag names. Programmatic check (NOT integer exit code).
    #[test]
    fn cli_encoder_codec_both_set_returns_conflict_error() {
        let result = Cli::try_parse_from([
            "relativist",
            "compute",
            "--encoder",
            "horner",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1],"x":0}"#,
        ]);
        let err = result.expect_err("clap MUST reject conflicting --encoder + --codec");
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        let rendered = err.to_string();
        assert!(
            rendered.contains("--encoder"),
            "error must mention --encoder"
        );
        assert!(rendered.contains("--codec"), "error must mention --codec");

        // EC-1: reverse order — same conflict.
        let result_rev = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--encoder",
            "horner",
            "--input",
            r#"{"coeffs":[1],"x":0}"#,
        ]);
        let err_rev = result_rev.expect_err("reverse-order conflict");
        assert_eq!(err_rev.kind(), clap::error::ErrorKind::ArgumentConflict);

        // EC-2: different values still conflict (mutex on flag names).
        let result_diff = Cli::try_parse_from([
            "relativist",
            "compute",
            "--encoder",
            "horner",
            "--codec",
            "church_add",
        ]);
        let err_diff = result_diff.expect_err("different-values conflict");
        assert_eq!(err_diff.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    // UT-0717-05: --codec set without --input parses, runtime rejects
    // with Config error mentioning --input.
    //
    // (Runtime side covered in commands.rs `run_compute_encoder_without_input_errors`.)
    #[test]
    fn cli_codec_set_input_missing_parses_at_clap_layer() {
        let cli = Cli::try_parse_from(["relativist", "compute", "--codec", "horner"]).unwrap();
        match cli.command {
            Command::Compute(args) => {
                assert_eq!(args.codec.as_deref(), Some("horner"));
                assert!(args.encoder.is_none());
                assert!(args.input.is_none());
            }
            _ => panic!("expected Compute"),
        }
    }

    // UT-0717-06 / R21 dual-form: both --encoder and --codec MUST appear
    // separately in `compute --help` (NOT as a single flag with aliases).
    #[test]
    fn clap_help_lists_encoder_and_codec_separately() {
        use clap::CommandFactory;
        let mut cmd = Cli::command();
        let help_text = cmd
            .find_subcommand_mut("compute")
            .expect("compute subcommand exists")
            .render_help()
            .to_string();

        assert!(help_text.contains("--encoder"), "--encoder MUST be in help");
        assert!(help_text.contains("--codec"), "--codec MUST be in help");

        // Each appears at least once on its own line.
        let encoder_lines = help_text
            .lines()
            .filter(|l| l.trim_start().starts_with("--encoder"))
            .count();
        let codec_lines = help_text
            .lines()
            .filter(|l| l.trim_start().starts_with("--codec"))
            .count();
        assert!(encoder_lines >= 1, "--encoder line missing");
        assert!(codec_lines >= 1, "--codec line missing");
    }

    // === Test helpers ===

    fn make_coordinator_args(workers: u32, max_rounds: Option<u32>) -> CoordinatorArgs {
        CoordinatorArgs {
            workers,
            bind: "127.0.0.1:9000".to_string(),
            input: PathBuf::from("test.bin"),
            max_rounds,
            strict_bsp: false,
            output: None,
            metrics: None,
            strategy: "round-robin".to_string(),
            log_format: None,
            token: None,
            token_file: std::path::PathBuf::from("./relativist-token"),
            transport: "tcp".to_string(),
            socket_path: None,
            no_tcp_nodelay: false,
            send_buffer: 4_194_304,
            recv_buffer: 4_194_304,
            keepalive: 30,
            compression_threshold: 1024,
            use_zero_copy: false,
            delta_mode: false,
            #[cfg(feature = "metrics")]
            metrics_port: None,
            #[cfg(feature = "tls")]
            tls_cert: None,
            #[cfg(feature = "tls")]
            tls_key: None,
            ..Default::default()
        }
    }

    fn make_worker_args(coordinator: &str) -> WorkerArgs {
        WorkerArgs {
            coordinator: coordinator.to_string(),
            log_format: None,
            token: None,
            daemon: false,
            transport: "tcp".to_string(),
            socket_path: None,
            no_tcp_nodelay: false,
            send_buffer: 4_194_304,
            recv_buffer: 4_194_304,
            keepalive: 30,
            compression_threshold: 1024,
            use_zero_copy: false,
            #[cfg(feature = "tls")]
            tls_ca: None,
        }
    }

    // === TASK-0102: config mapping tests ===

    #[test]
    fn test_build_grid_config() {
        let args = make_coordinator_args(4, Some(10));
        let config = build_grid_config(&args);
        assert_eq!(config.num_workers, 4);
        assert_eq!(config.max_rounds, Some(10));
    }

    // TASK-0390 UT-01: SPEC-19 R42 — absence of `--delta-mode` MUST leave
    // `delta_mode = false` on both the `CoordinatorArgs`/`LocalArgs` struct
    // and the derived `GridConfig`. A silent flip here would route every
    // default run through the delta path.
    #[test]
    fn cli_delta_mode_default_is_false_on_coordinator_and_local() {
        let coord_args = make_coordinator_args(4, None);
        assert!(
            !coord_args.delta_mode,
            "make_coordinator_args must default delta_mode = false"
        );
        let coord_cfg = build_grid_config(&coord_args);
        assert!(
            !coord_cfg.delta_mode,
            "build_grid_config must thread delta_mode = false (R42)"
        );

        let local_cli = Cli::try_parse_from([
            "relativist",
            "local",
            "--workers",
            "2",
            "--input",
            "test.bin",
        ])
        .unwrap();
        match local_cli.command {
            Command::Local(args) => {
                assert!(!args.delta_mode, "local --delta-mode default must be false");
                let cfg = build_grid_config_from_local(&args);
                assert!(
                    !cfg.delta_mode,
                    "build_grid_config_from_local must thread delta_mode = false (R42)"
                );
            }
            _ => panic!("expected Local"),
        }
    }

    // SPEC-20 UT: CLI defaults match R33a (TASK-0416).
    #[test]
    fn cli_defaults_match_r33a() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "1",
            "--input",
            "in.bin",
        ])
        .unwrap();
        if let Command::Coordinator(args) = cli.command {
            let cfg = build_grid_config(&args);
            assert!(!cfg.hybrid_coordinator);
            assert!(!cfg.elastic_departure);
            assert_eq!(cfg.solo_budget, 10_000);
            assert_eq!(cfg.initial_wait_timeout.as_secs(), 30);
        } else {
            panic!("expected Coordinator");
        }
    }

    // SPEC-20 UT: CLI hybrid flag sets field (TASK-0416).
    #[test]
    fn cli_hybrid_flag_sets_field() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "1",
            "--input",
            "in.bin",
            "--hybrid",
        ])
        .unwrap();
        if let Command::Coordinator(args) = cli.command {
            let cfg = build_grid_config(&args);
            assert!(cfg.hybrid_coordinator);
            assert!(cfg.elastic_join, "normalize must auto-enable elastic_join");
        }
    }

    // SPEC-20 UT: CLI join window flags (TASK-0416).
    #[test]
    fn cli_join_window_flags() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "1",
            "--input",
            "in.bin",
            "--join-window-min-ms",
            "100",
            "--join-window-max-ms",
            "1000",
        ])
        .unwrap();
        if let Command::Coordinator(args) = cli.command {
            let cfg = build_grid_config(&args);
            assert_eq!(cfg.join_window_min.as_millis(), 100);
            assert_eq!(cfg.join_window_max.as_millis(), 1000);
        }
    }

    // TASK-0390 UT-02: SPEC-19 R41 — `--delta-mode` on the coordinator
    // subcommand parses and reaches `GridConfig.delta_mode = true`.
    #[test]
    fn cli_delta_mode_flag_threads_through_coordinator() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
            "--delta-mode",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert!(args.delta_mode, "--delta-mode must set args.delta_mode");
                let cfg = build_grid_config(&args);
                assert!(
                    cfg.delta_mode,
                    "build_grid_config must thread delta_mode = true"
                );
            }
            _ => panic!("expected Coordinator"),
        }
    }

    // TASK-0390 UT-03: SPEC-19 R41 — `--delta-mode` on the local subcommand
    // parses and reaches `GridConfig.delta_mode = true`.
    #[test]
    fn cli_delta_mode_flag_threads_through_local() {
        let cli = Cli::try_parse_from([
            "relativist",
            "local",
            "--workers",
            "2",
            "--input",
            "test.bin",
            "--delta-mode",
        ])
        .unwrap();
        match cli.command {
            Command::Local(args) => {
                assert!(args.delta_mode, "--delta-mode must set args.delta_mode");
                let cfg = build_grid_config_from_local(&args);
                assert!(
                    cfg.delta_mode,
                    "build_grid_config_from_local must thread delta_mode = true"
                );
            }
            _ => panic!("expected Local"),
        }
    }

    // TASK-0397 UT-0397-04 (coordinator): SPEC-19 R43 — `--delta-mode`
    // on the coordinator subcommand MUST normalize through
    // `build_grid_config`, setting `coordinator_free_rounds = true` by
    // default even though the CLI does not expose a flag for that field.
    // This is the CLI-integration regression canary for DC-0397-B option
    // (a)+(b): normalization fires automatically on CLI construction.
    #[test]
    fn ut_0397_04_build_grid_config_with_delta_mode_flag_normalizes_coordinator_free_rounds() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
            "--delta-mode",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert!(args.delta_mode);
                let cfg = build_grid_config(&args);
                assert!(cfg.delta_mode, "build_grid_config threads delta_mode");
                assert!(
                    cfg.coordinator_free_rounds,
                    "SPEC-19 R43: build_grid_config must normalize \
                     coordinator_free_rounds=true under delta_mode=true"
                );
                assert_eq!(cfg.num_workers, 4);
            }
            _ => panic!("expected Coordinator"),
        }
    }

    // TASK-0397 UT-0397-04 (local mirror): same as above for the local
    // subcommand, exercising `build_grid_config_from_local`.
    #[test]
    fn ut_0397_04_build_grid_config_from_local_with_delta_mode_flag_normalizes_coordinator_free_rounds(
    ) {
        let cli = Cli::try_parse_from([
            "relativist",
            "local",
            "--workers",
            "2",
            "--input",
            "test.bin",
            "--delta-mode",
        ])
        .unwrap();
        match cli.command {
            Command::Local(args) => {
                assert!(args.delta_mode);
                let cfg = build_grid_config_from_local(&args);
                assert!(cfg.delta_mode);
                assert!(
                    cfg.coordinator_free_rounds,
                    "SPEC-19 R43: build_grid_config_from_local must normalize \
                     coordinator_free_rounds=true under delta_mode=true"
                );
                assert_eq!(cfg.num_workers, 2);
            }
            _ => panic!("expected Local"),
        }
    }

    // TASK-0397 — negative-path sanity: absence of --delta-mode leaves
    // coordinator_free_rounds=false (R42 baseline preserved through
    // normalize's no-op branch).
    #[test]
    fn ut_0397_build_grid_config_without_delta_mode_preserves_r42_baseline() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert!(!args.delta_mode);
                let cfg = build_grid_config(&args);
                assert!(!cfg.delta_mode);
                assert!(
                    !cfg.coordinator_free_rounds,
                    "R42 baseline: without --delta-mode, coordinator_free_rounds stays false"
                );
            }
            _ => panic!("expected Coordinator"),
        }
    }

    #[test]
    fn test_build_node_config_coordinator() {
        let args = make_coordinator_args(8, None);
        let config = build_node_config_coordinator(&args).unwrap();
        assert_eq!(config.bind, "127.0.0.1:9000".parse::<SocketAddr>().unwrap());
        assert_eq!(config.num_workers, 8);
        assert_eq!(
            config.worker_connect_timeout,
            std::time::Duration::from_secs(120)
        );
        assert_eq!(config.collect_timeout, std::time::Duration::from_secs(600));
    }

    #[test]
    fn test_build_node_config_worker_valid() {
        let args = make_worker_args("127.0.0.1:9000");
        let config = build_node_config_worker(&args).unwrap();
        assert_eq!(config.bind, "127.0.0.1:9000".parse::<SocketAddr>().unwrap());
    }

    #[test]
    fn test_build_node_config_worker_invalid() {
        let args = make_worker_args("not-an-address");
        let result = build_node_config_worker(&args);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_strategy_round_robin() {
        let strategy = parse_strategy("round-robin");
        assert!(strategy.is_ok());
    }

    #[test]
    fn test_parse_strategy_unknown() {
        let strategy = parse_strategy("unknown-strategy");
        assert!(strategy.is_err());
    }

    // === resolve_bind_address tests ===

    #[test]
    fn test_resolve_bind_standard_ip() {
        let addr = resolve_bind_address("0.0.0.0:9000").unwrap();
        assert_eq!(addr, "0.0.0.0:9000".parse::<SocketAddr>().unwrap());
    }

    #[test]
    fn test_resolve_bind_localhost_default() {
        let addr = resolve_bind_address("127.0.0.1:9000").unwrap();
        assert_eq!(addr, "127.0.0.1:9000".parse::<SocketAddr>().unwrap());
    }

    #[test]
    fn test_resolve_bind_tailscale_no_daemon() {
        // If Tailscale is not installed, should return a clear error.
        // This test passes in CI where Tailscale is not available.
        let result = resolve_bind_address("tailscale:9000");
        // We can't assert success (depends on environment), but we CAN assert
        // that it doesn't panic and returns a meaningful error if Tailscale is absent.
        if let Err(e) = result {
            let err = e.to_string();
            assert!(err.contains("tailscale") || err.contains("Tailscale"));
        }
    }

    #[test]
    fn test_resolve_bind_tailscale_default_port() {
        let result = resolve_bind_address("tailscale");
        if let Ok(addr) = result {
            assert_eq!(addr.port(), 9000);
        }
        // If Tailscale not installed, error is acceptable
    }

    #[test]
    fn test_resolve_bind_invalid() {
        let result = resolve_bind_address("not-a-valid-address");
        assert!(result.is_err());
    }

    // === TASK-0310: CLI transport flag tests ===

    // CL1: coordinator transport flags parse correctly
    #[test]
    fn test_parse_coordinator_transport_flags() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "-w",
            "2",
            "-i",
            "input.bin",
            "--transport",
            "tcp",
            "--send-buffer",
            "2097152",
            "--recv-buffer",
            "2097152",
            "--keepalive",
            "60",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.transport, "tcp");
                assert_eq!(args.send_buffer, 2_097_152);
                assert_eq!(args.recv_buffer, 2_097_152);
                assert_eq!(args.keepalive, 60);
                assert!(!args.no_tcp_nodelay); // default: TCP_NODELAY on
                assert!(args.socket_path.is_none());
            }
            _ => panic!("expected Coordinator"),
        }
    }

    // CL5: worker transport flags parse correctly
    #[test]
    fn test_parse_worker_transport_flags() {
        let cli = Cli::try_parse_from([
            "relativist",
            "worker",
            "-c",
            "127.0.0.1:9000",
            "--transport",
            "tcp",
            "--keepalive",
            "0",
        ])
        .unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert_eq!(args.transport, "tcp");
                assert_eq!(args.keepalive, 0);
            }
            _ => panic!("expected Worker"),
        }
    }

    // CL3: --transport=unix on Windows produces config error (R31)
    #[cfg(not(unix))]
    #[test]
    fn test_transport_unix_on_windows_error() {
        let mut args = make_coordinator_args(4, None);
        args.transport = "unix".to_string();
        let result = build_node_config_coordinator(&args);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not supported"));
    }

    // Transport config populated correctly from CLI
    #[test]
    fn test_build_node_config_coordinator_transport() {
        let mut args = make_coordinator_args(4, None);
        args.keepalive = 60;
        args.send_buffer = 2_097_152;
        let config = build_node_config_coordinator(&args).unwrap();
        assert_eq!(
            config.transport.keepalive_idle,
            Some(std::time::Duration::from_secs(60))
        );
        assert_eq!(config.transport.send_buffer_bytes, Some(2_097_152));
        assert!(config.transport.tcp_nodelay);
    }

    // keepalive=0 disables keepalive
    #[test]
    fn test_build_node_config_keepalive_disabled() {
        let mut args = make_coordinator_args(4, None);
        args.keepalive = 0;
        let config = build_node_config_coordinator(&args).unwrap();
        assert!(config.transport.keepalive_idle.is_none());
    }

    // --no-tcp-nodelay disables TCP_NODELAY
    #[test]
    fn test_build_node_config_no_tcp_nodelay() {
        let mut args = make_coordinator_args(4, None);
        args.no_tcp_nodelay = true;
        let config = build_node_config_coordinator(&args).unwrap();
        assert!(!config.transport.tcp_nodelay);
    }

    // Worker transport config populated correctly
    #[test]
    fn test_build_node_config_worker_transport() {
        let mut args = make_worker_args("127.0.0.1:9000");
        args.send_buffer = 1_048_576;
        args.recv_buffer = 1_048_576;
        let config = build_node_config_worker(&args).unwrap();
        assert_eq!(config.transport.send_buffer_bytes, Some(1_048_576));
        assert_eq!(config.transport.recv_buffer_bytes, Some(1_048_576));
    }

    // Unknown transport backend produces error
    #[test]
    fn test_build_node_config_unknown_transport() {
        let mut args = make_coordinator_args(4, None);
        args.transport = "quic".to_string();
        let result = build_node_config_coordinator(&args);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("unknown transport"));
    }

    /// TASK-0346 R8: `--compression-threshold` flag threads through CLI →
    /// CoordinatorArgs → TransportConfig (SPEC-18 R37).
    #[test]
    fn cli_compression_threshold_flag_threads_through_coordinator() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
            "--compression-threshold",
            "2048",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.compression_threshold, 2048);
                let cfg = build_node_config_coordinator(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, 2048);
            }
            _ => panic!("expected Coordinator"),
        }
    }

    /// TASK-0346 R8 (worker side): same flag works on the worker subcommand.
    #[test]
    fn cli_compression_threshold_flag_threads_through_worker() {
        let cli = Cli::try_parse_from([
            "relativist",
            "worker",
            "-c",
            "127.0.0.1:9000",
            "--compression-threshold",
            "8192",
        ])
        .unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert_eq!(args.compression_threshold, 8192);
                let cfg = build_node_config_worker(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, 8192);
            }
            _ => panic!("expected Worker"),
        }
    }

    /// TASK-0346 R9 (CLI default): omitting the flag yields the 1024 default.
    #[test]
    fn cli_compression_threshold_default_is_1024() {
        let args = make_coordinator_args(4, None);
        assert_eq!(args.compression_threshold, 1024);
        let cfg = build_node_config_coordinator(&args).unwrap();
        assert_eq!(cfg.transport.compression_threshold, 1024);
    }

    // === SPEC-18 §3.3 — QA stage adversarial probes ===

    /// QA probe #7 (CLI side): `--compression-threshold 0` parses without
    /// error and propagates 0 all the way through to `TransportConfig`.
    /// Pairs with `frame::tests::qa_probe_7_threshold_zero_compresses_minimal_message`,
    /// which verifies the wire-level effect of that 0.
    #[test]
    fn qa_probe_7_cli_threshold_zero_threads_through_coordinator_and_worker() {
        let coord_cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "-w",
            "4",
            "--input",
            "input.bin",
            "--compression-threshold",
            "0",
        ])
        .unwrap();
        match coord_cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.compression_threshold, 0);
                let cfg = build_node_config_coordinator(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, 0);
            }
            _ => panic!("expected Coordinator"),
        }

        let worker_cli = Cli::try_parse_from([
            "relativist",
            "worker",
            "-c",
            "127.0.0.1:9000",
            "--compression-threshold",
            "0",
        ])
        .unwrap();
        match worker_cli.command {
            Command::Worker(args) => {
                assert_eq!(args.compression_threshold, 0);
                let cfg = build_node_config_worker(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, 0);
            }
            _ => panic!("expected Worker"),
        }
    }

    /// QA probe #8 (CLI side): `--compression-threshold` accepts the
    /// `usize::MAX` literal (`18446744073709551615` on 64-bit hosts) and
    /// threads it through. Pairs with
    /// `frame::tests::qa_probe_8_threshold_usize_max_skips_compression_on_large_message`.
    #[test]
    fn qa_probe_8_cli_threshold_usize_max_threads_through_coordinator_and_worker() {
        // The literal must match `usize::MAX` on the target. On 32-bit
        // hosts (which Relativist does not officially support) this would
        // need a different literal; the assertion below makes the
        // assumption explicit.
        let max_literal = format!("{}", usize::MAX);

        let coord_cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "-w",
            "4",
            "--input",
            "input.bin",
            "--compression-threshold",
            &max_literal,
        ])
        .unwrap();
        match coord_cli.command {
            Command::Coordinator(args) => {
                assert_eq!(args.compression_threshold, usize::MAX);
                let cfg = build_node_config_coordinator(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, usize::MAX);
            }
            _ => panic!("expected Coordinator"),
        }

        let worker_cli = Cli::try_parse_from([
            "relativist",
            "worker",
            "-c",
            "127.0.0.1:9000",
            "--compression-threshold",
            &max_literal,
        ])
        .unwrap();
        match worker_cli.command {
            Command::Worker(args) => {
                assert_eq!(args.compression_threshold, usize::MAX);
                let cfg = build_node_config_worker(&args).unwrap();
                assert_eq!(cfg.transport.compression_threshold, usize::MAX);
            }
            _ => panic!("expected Worker"),
        }
    }

    // === TASK-0358: --use-zero-copy CLI flag (SPEC-18 §3.5 R36/R37) ===

    /// UT-0358-CLI-01: omitting `--use-zero-copy` keeps the default `false`
    /// on both subcommands (R20 / R37 — opt-in by design).
    #[test]
    fn cli_use_zero_copy_default_is_false_on_both_subcommands() {
        let coord_args = make_coordinator_args(4, None);
        assert!(!coord_args.use_zero_copy);
        let coord_cfg = build_node_config_coordinator(&coord_args).unwrap();
        assert!(!coord_cfg.transport.use_zero_copy);

        let worker_args = make_worker_args("127.0.0.1:9000");
        assert!(!worker_args.use_zero_copy);
        let worker_cfg = build_node_config_worker(&worker_args).unwrap();
        assert!(!worker_cfg.transport.use_zero_copy);
    }

    /// UT-0358-CLI-02: `--use-zero-copy` parses on the coordinator
    /// subcommand and threads through to `TransportConfig.use_zero_copy`.
    #[test]
    fn cli_use_zero_copy_flag_threads_through_coordinator() {
        let cli = Cli::try_parse_from([
            "relativist",
            "coordinator",
            "--workers",
            "4",
            "--input",
            "input.bin",
            "--use-zero-copy",
        ])
        .unwrap();
        match cli.command {
            Command::Coordinator(args) => {
                assert!(args.use_zero_copy);
                let cfg = build_node_config_coordinator(&args).unwrap();
                assert!(cfg.transport.use_zero_copy);
            }
            _ => panic!("expected Coordinator"),
        }
    }

    /// UT-0358-CLI-03: `--use-zero-copy` parses on the worker subcommand
    /// and threads through.
    #[test]
    fn cli_use_zero_copy_flag_threads_through_worker() {
        let cli = Cli::try_parse_from([
            "relativist",
            "worker",
            "-c",
            "127.0.0.1:9000",
            "--use-zero-copy",
        ])
        .unwrap();
        match cli.command {
            Command::Worker(args) => {
                assert!(args.use_zero_copy);
                let cfg = build_node_config_worker(&args).unwrap();
                assert!(cfg.transport.use_zero_copy);
            }
            _ => panic!("expected Worker"),
        }
    }

    // ------------------------------------------------------------------
    // TASK-0728 / D-017: compute --encode-only CLI parser tests.
    // (Acceptance criteria AC1, AC5 — parser-side.)
    // ------------------------------------------------------------------

    // UT-0728-01: `--encode-only` without `--output` fails clap parsing
    // (clap `requires = "output"` on the field).
    #[test]
    fn encode_only_requires_output_flag() {
        let res = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,2,3],"x":10}"#,
            "--encode-only",
        ]);
        let err = res.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::MissingRequiredArgument);
        let msg = err.to_string();
        assert!(
            msg.contains("--output") || msg.to_lowercase().contains("output"),
            "missing-output error must mention --output, got: {msg}"
        );
    }

    // UT-0728-02: `--encode-only --output x.bin` parses successfully; field set.
    #[test]
    fn encode_only_with_output_parses_successfully() {
        let cli = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,2,3],"x":10}"#,
            "--encode-only",
            "--output",
            "/tmp/out.bin",
        ])
        .expect("parse must succeed");
        match cli.command {
            Command::Compute(args) => {
                assert!(args.encode_only, "encode_only must be true");
                assert_eq!(
                    args.output.as_deref(),
                    Some(std::path::Path::new("/tmp/out.bin"))
                );
                assert_eq!(args.codec.as_deref(), Some("horner"));
            }
            other => panic!("expected Compute, got {other:?}"),
        }
    }

    // UT-0728-03: without `--encode-only`, the bool defaults to false
    // (backward compatibility — existing `--output` semantics untouched).
    #[test]
    fn encode_only_default_is_false_when_omitted() {
        let cli = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,2,3],"x":10}"#,
            "--output",
            "/tmp/reduced.bin",
        ])
        .unwrap();
        match cli.command {
            Command::Compute(args) => assert!(!args.encode_only),
            _ => unreachable!(),
        }
    }

    // ------------------------------------------------------------------
    // TASK-0729 / D-017: `decode` subcommand CLI parser tests.
    // ------------------------------------------------------------------

    // UT-0729-01: happy path — `--codec horner --input x.bin` parses;
    // output defaults to None.
    #[test]
    fn decode_parses_with_codec_and_input() {
        let cli = Cli::try_parse_from([
            "relativist",
            "decode",
            "--codec",
            "horner",
            "--input",
            "/tmp/x.bin",
        ])
        .expect("parse");
        match cli.command {
            Command::Decode(args) => {
                assert_eq!(args.codec.as_deref(), Some("horner"));
                assert!(args.encoder.is_none());
                assert_eq!(args.input, PathBuf::from("/tmp/x.bin"));
                assert!(args.output.is_none());
            }
            _ => panic!("expected Decode"),
        }
    }

    // UT-0729-02: passing both `--codec` and `--encoder` MUST fail at
    // parse time via clap `conflicts_with`.
    #[test]
    fn decode_codec_and_encoder_together_fails() {
        let res = Cli::try_parse_from([
            "relativist",
            "decode",
            "--codec",
            "horner",
            "--encoder",
            "horner",
            "--input",
            "/tmp/x.bin",
        ]);
        let err = res.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    // UT-0729-03: `--encoder` accepted as alias for `--codec`.
    #[test]
    fn decode_encoder_alias_parses() {
        let cli = Cli::try_parse_from([
            "relativist",
            "decode",
            "--encoder",
            "horner",
            "--input",
            "/tmp/x.bin",
        ])
        .expect("parse");
        match cli.command {
            Command::Decode(args) => {
                assert_eq!(args.encoder.as_deref(), Some("horner"));
                assert!(args.codec.is_none());
            }
            _ => panic!("expected Decode"),
        }
    }

    // UT-0729-04: missing `--input` fails parsing (it is a required
    // `PathBuf`, not `Option`).
    #[test]
    fn decode_requires_input_path() {
        let res = Cli::try_parse_from(["relativist", "decode", "--codec", "horner"]);
        let err = res.unwrap_err();
        assert_eq!(err.kind(), clap::error::ErrorKind::MissingRequiredArgument);
    }

    // UT-0731-08: CLI parity — `compute --encode-only ...` and `decode
    // ...` co-exist cleanly.
    #[test]
    fn cli_parity_encode_only_and_decode_subcommand() {
        let a = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,2,3],"x":10}"#,
            "--encode-only",
            "--output",
            "/tmp/x.bin",
        ])
        .expect("encode-only path parses");
        let b = Cli::try_parse_from([
            "relativist",
            "decode",
            "--codec",
            "horner",
            "--input",
            "/tmp/x.bin",
        ])
        .expect("decode subcommand parses");
        assert!(matches!(a.command, Command::Compute(ref args) if args.encode_only));
        assert!(matches!(b.command, Command::Decode(_)));
    }

    // UT-0728-04: clap `requires` is one-directional; omitting BOTH
    // `--encode-only` AND `--output` is legal (legacy mode).
    #[test]
    fn encode_only_does_not_require_output_when_absent_from_args() {
        let cli = Cli::try_parse_from([
            "relativist",
            "compute",
            "--codec",
            "horner",
            "--input",
            r#"{"coeffs":[1,2,3],"x":10}"#,
        ])
        .expect("parse must succeed");
        match cli.command {
            Command::Compute(args) => {
                assert!(!args.encode_only);
                assert!(args.output.is_none());
            }
            _ => unreachable!(),
        }
    }

    /// The `coordinator` and `worker` commands in the code blocks of `text`, as
    /// argument lists. A word with a shell variable in it becomes `1`.
    fn documented_commands(text: &str) -> Vec<Vec<String>> {
        let (mut commands, mut line, mut in_block) = (Vec::new(), String::new(), false);
        for raw in text.lines() {
            if raw.trim_start().starts_with("```") {
                in_block = !in_block;
                continue;
            }
            if !in_block || raw.trim_start().starts_with('#') {
                continue;
            }
            if let Some(head) = raw.trim_end().strip_suffix('\\') {
                line.push_str(head);
                line.push(' ');
                continue;
            }
            line.push_str(raw);
            // `$(...)` holds spaces: make it one variable before the split.
            while let Some(start) = line.find("$(") {
                let end = start + line[start..].find(')').expect("unclosed `$(`");
                line.replace_range(start..=end, "$SUB");
            }
            let line = std::mem::take(&mut line).replace('"', "");
            let words: Vec<&str> = line.split_whitespace().collect();
            let Some(at) = words.windows(2).position(|w| {
                (w[0] == "--" || w[0].starts_with("relativist"))
                    && matches!(w[1], "coordinator" | "worker")
            }) else {
                continue;
            };
            let args = words[at + 1..]
                .iter()
                .take_while(|w| !(w.contains('>') || matches!(**w, "|" | "||" | "&&" | "&")))
                .map(|w| if w.contains('$') { "1" } else { *w });
            commands.push(
                std::iter::once("relativist")
                    .chain(args)
                    .map(String::from)
                    .collect(),
            );
        }
        commands
    }

    #[test]
    fn documented_commands_parse() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut errors = Vec::new();
        // The counts stop the test from passing because it found nothing.
        for (file, count) in [
            ("CONTRIBUTING.md", 2),
            ("docs/benchmarks/phase-3-lan.md", 10),
            ("docs/reference/troubleshooting.md", 0),
        ] {
            let text = std::fs::read_to_string(root.join(file)).expect(file);
            let commands = documented_commands(&text);
            assert_eq!(commands.len(), count, "commands found in {file}");
            for command in commands {
                if let Err(e) = Cli::try_parse_from(&command) {
                    let message = e.to_string();
                    let first = message.lines().next().unwrap_or_default();
                    errors.push(format!("{file}: {}\n    {first}", command.join(" ")));
                }
            }
        }
        assert!(errors.is_empty(), "\n{}", errors.join("\n"));
    }
}
