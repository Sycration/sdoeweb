//! sdoeweb: a web server for the sdoe design-of-experiments engine.
//!
//! The server keeps no accounts and no data between requests. Every page
//! carries the project in a form field; each request loads it into a fresh
//! engine, runs the requested command and returns the next page.

mod app;
mod ctx;
mod docs;
mod examples;
mod pages;
mod plot_svg;
mod server;
mod state;
mod ui;

use clap::{Parser, ValueEnum};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Mutex;
use tracing_subscriber::EnvFilter;

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LogFormat {
    /// Human-readable lines
    Text,
    /// One JSON object per line
    Json,
}

/// Web server for the sdoe design-of-experiments engine.
///
/// The server stores nothing: projects live in the browser page and as files
/// the user downloads. All calculations run on the server.
#[derive(Parser, Debug)]
#[command(version, about, long_about)]
pub struct Args {
    /// Address to listen on
    #[arg(short, long, default_value = "127.0.0.1", env = "SDOEWEB_BIND")]
    pub bind: IpAddr,

    /// Port to listen on
    #[arg(short, long, default_value_t = 8080, env = "SDOEWEB_PORT")]
    pub port: u16,

    /// Log level: error, warn, info, debug or trace (RUST_LOG overrides it)
    #[arg(short, long, default_value = "info", env = "SDOEWEB_LOG")]
    pub log_level: String,

    /// Log line format
    #[arg(long, value_enum, default_value_t = LogFormat::Text, env = "SDOEWEB_LOG_FORMAT")]
    log_format: LogFormat,

    /// Append the log to this file instead of writing it to standard error
    #[arg(long, value_name = "FILE", env = "SDOEWEB_LOG_FILE")]
    log_file: Option<PathBuf>,

    /// Do not log one line per request
    #[arg(long)]
    pub no_access_log: bool,

    /// Largest accepted request, in MiB (uploads and the project carried by each page)
    #[arg(long, default_value_t = 32, value_name = "MIB", env = "SDOEWEB_MAX_REQUEST_MIB")]
    pub max_request_mib: usize,

    /// Number of calculations that run at the same time (default: number of CPUs)
    #[arg(long, value_name = "N", env = "SDOEWEB_MAX_CONCURRENT")]
    pub max_concurrent: Option<usize>,

    /// Seconds a request may take before it is answered with an error
    #[arg(long, default_value_t = 300, value_name = "SECONDS", env = "SDOEWEB_TIMEOUT")]
    pub timeout: u64,

    /// Seconds a request may wait for a free calculation slot
    #[arg(long, default_value_t = 60, value_name = "SECONDS", env = "SDOEWEB_QUEUE_TIMEOUT")]
    pub queue_timeout: u64,

    /// Largest size of the undo history carried by a page, in KiB (older steps are dropped)
    #[arg(long, default_value_t = 2048, value_name = "KIB", env = "SDOEWEB_MAX_HISTORY_KIB")]
    pub max_history_kib: usize,
}

fn init_logging(args: &Args) -> Result<(), String> {
    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(format!("sdoeweb={0},tower_http={0},warn", args.log_level)))
        .map_err(|e| format!("invalid log level '{}': {e}", args.log_level))?;
    let builder = tracing_subscriber::fmt().with_env_filter(filter).with_target(false);
    match (&args.log_file, args.log_format) {
        (Some(path), format) => {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("cannot open log file {}: {e}", path.display()))?;
            let w = Mutex::new(file);
            match format {
                LogFormat::Text => builder.with_ansi(false).with_writer(w).init(),
                LogFormat::Json => builder.json().with_writer(w).init(),
            }
        }
        (None, LogFormat::Text) => builder.with_writer(std::io::stderr).init(),
        (None, LogFormat::Json) => builder.json().with_writer(std::io::stderr).init(),
    }
    Ok(())
}

fn main() {
    let args = Args::parse();
    if let Err(e) = init_logging(&args) {
        eprintln!("sdoeweb: {e}");
        std::process::exit(2);
    }
    let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
    let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("cannot start the runtime: {e}");
            std::process::exit(1);
        }
    };
    if let Err(e) = runtime.block_on(server::run(args, workers)) {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}
