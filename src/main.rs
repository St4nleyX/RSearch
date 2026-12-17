// SPDX-License-Identifier: AGPL-3.0-or-later

mod engines;
mod fetch;
mod search;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use rustxng::aggregator::Searcher;
use rustxng::settings::{Profile, Settings};

/// Output format shared across subcommands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Md,
    Json,
    Jsonl,
}

/// Portable single-binary metasearch and page-reader CLI powered by RustXNG.
#[derive(Debug, Parser)]
#[command(
    name = "rsearch",
    version,
    about = "Portable single-binary metasearch and page-reader CLI powered by RustXNG"
)]
pub struct Cli {
    /// Provider profile (standard, full, clean) [env: RUSTXNG_PROFILE]
    #[arg(long, global = true, value_name = "PROFILE")]
    pub profile: Option<String>,

    /// Settings TOML/YAML file layered over the selected profile [env: SEARXNG_SETTINGS_PATH]
    #[arg(short = 'c', long, global = true, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Output format
    #[arg(long, global = true, value_enum, default_value_t = OutputFormat::Md)]
    pub format: OutputFormat,

    /// Suppress profile notices and warning logs on stderr
    #[arg(short = 'q', long, global = true)]
    pub quiet: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run a metasearch query across enabled engines
    Search(SearchCmd),
    /// Fetch and extract readable Markdown or plain text from a URL
    #[command(visible_alias = "read")]
    Fetch(FetchCmd),
    /// List enabled engines for the active profile
    Engines(EnginesCmd),
    /// Probe enabled engines once and report health and latency
    #[command(visible_alias = "check-engines")]
    Probe(ProbeCmd),
}

#[derive(Debug, Args)]
pub struct SearchCmd {
    /// Search query terms (supports RustXNG/SearXNG bangs such as !wp or !gh)
    #[arg(required = true, num_args = 1..)]
    pub query: Vec<String>,

    /// Maximum number of results to return (1..=50)
    #[arg(short = 'n', long, default_value_t = 8)]
    pub limit: usize,

    /// Result offset within ranked results
    #[arg(long, default_value_t = 0)]
    pub offset: usize,

    /// Comma-separated categories (e.g. general,it,science,news)
    #[arg(long)]
    pub categories: Option<String>,

    /// Comma-separated explicit engines (e.g. wikipedia,github,hackernews)
    #[arg(long)]
    pub engines: Option<String>,

    /// Fail when explicit engine names are unknown instead of falling back
    #[arg(long)]
    pub strict_engines: bool,

    /// Search language code (e.g. en, ja, zh)
    #[arg(long, default_value = "")]
    pub lang: String,

    /// Time range filter (day, week, month, year)
    #[arg(long)]
    pub time_range: Option<String>,

    /// Comma-separated domains to keep
    #[arg(long)]
    pub include_domains: Option<String>,

    /// Comma-separated domains to exclude
    #[arg(long)]
    pub exclude_domains: Option<String>,

    /// Per-search timeout limit in seconds (0 < timeout <= 60)
    #[arg(long)]
    pub timeout: Option<f64>,

    /// Maximum characters per result snippet
    #[arg(long, default_value_t = 500)]
    pub snippet_chars: usize,

    /// Total stdout character budget (trims snippets, then trailing results)
    #[arg(long)]
    pub max_chars: Option<usize>,

    /// Fetch readable page text for top search results
    #[arg(long, visible_alias = "fetch")]
    pub raw_content: bool,

    /// Explicit Accept-Language header for raw-content fetching
    #[arg(long, default_value = "")]
    pub accept_language: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FetchMode {
    Markdown,
    Text,
}

#[derive(Debug, Args)]
pub struct FetchCmd {
    /// Public http(s) URL to fetch and extract
    pub url: String,

    /// Extraction mode
    #[arg(long, value_enum, default_value_t = FetchMode::Markdown)]
    pub mode: FetchMode,

    /// Maximum Unicode characters to return (1..=200000)
    #[arg(long, default_value_t = 8000)]
    pub max_chars: usize,

    /// Starting Unicode character offset (< 200000)
    #[arg(long, default_value_t = 0)]
    pub offset: usize,

    /// Optional query terms to extract up to 3 relevant passages from the full page
    #[arg(long, default_value = "")]
    pub query: String,

    /// Explicit Accept-Language header preference
    #[arg(long, default_value = "")]
    pub accept_language: String,

    /// Extract structured JSON-LD / definition-list / table records (HTML mode only)
    #[arg(long)]
    pub records: bool,
}

#[derive(Debug, Args)]
pub struct EnginesCmd {
    /// Filter engines by category (case-insensitive)
    #[arg(long)]
    pub category: Option<String>,
}

#[derive(Debug, Args)]
pub struct ProbeCmd {
    /// Probe query text
    #[arg(long, default_value = "rust")]
    pub query: String,

    /// Per-engine timeout in seconds (> 0)
    #[arg(long, default_value_t = 5.0)]
    pub timeout: f64,

    /// Maximum concurrent engine probes
    #[arg(long, default_value_t = 4)]
    pub concurrency: usize,
}

/// Unified application error separating validation (exit 2) from runtime failures (exit 1).
#[derive(Debug)]
pub enum AppError {
    Validation(String),
    Runtime {
        message: String,
        kind: Option<&'static str>,
        url: Option<String>,
    },
}

impl AppError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn runtime(msg: impl Into<String>) -> Self {
        Self::Runtime {
            message: msg.into(),
            kind: None,
            url: None,
        }
    }

    pub fn fetch_runtime(url: impl Into<String>, kind: &'static str, msg: impl Into<String>) -> Self {
        Self::Runtime {
            message: msg.into(),
            kind: Some(kind),
            url: Some(url.into()),
        }
    }

    fn exit_code(&self) -> ExitCode {
        match self {
            Self::Validation(_) => ExitCode::from(2),
            Self::Runtime { .. } => ExitCode::from(1),
        }
    }

    fn report(&self, format: OutputFormat) {
        match (self, format) {
            (Self::Runtime { message, kind: Some(kind), url: Some(url) }, OutputFormat::Json | OutputFormat::Jsonl) => {
                let obj = serde_json::json!({
                    "url": url,
                    "status": "error",
                    "error_kind": kind,
                    "error": message,
                });
                println!("{obj}");
            }
            (Self::Runtime { message, .. }, OutputFormat::Json | OutputFormat::Jsonl) => {
                let obj = serde_json::json!({
                    "status": "error",
                    "error": message,
                });
                println!("{obj}");
            }
            (Self::Validation(message), _) | (Self::Runtime { message, .. }, OutputFormat::Md) => {
                eprintln!("error: {message}");
            }
        }
    }
}

/// Split a comma-separated optional CLI argument into trimmed, non-empty strings.
pub fn parse_csv(value: &Option<String>) -> Vec<String> {
    value
        .as_deref()
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn init_logging(quiet: bool) {
    let default_level = if quiet { "error" } else { "warn" };
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default_level));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .try_init();
}

fn resolve_profile(cli_profile: Option<&str>) -> Result<Profile, AppError> {
    match cli_profile {
        Some(raw) => Profile::parse(raw).map_err(AppError::validation),
        None => Profile::from_env()
            .map_err(AppError::validation)
            .map(|opt| opt.unwrap_or(Profile::Standard)),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    init_logging(cli.quiet);

    let format = cli.format;
    match run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            err.report(format);
            err.exit_code()
        }
    }
}

async fn run(cli: Cli) -> Result<(), AppError> {
    let profile = resolve_profile(cli.profile.as_deref())?;
    let settings_path = cli.config.or_else(Settings::path_from_env);
    let settings = Settings::load_profile(settings_path.as_deref(), profile)
        .map_err(|err| AppError::runtime(err.to_string()))?;

    if profile == Profile::Full && !cli.quiet {
        eprintln!(
            "notice: full profile enables HTML providers whose terms may restrict automated access."
        );
    }

    let searcher = Searcher::new(settings).map_err(|err| AppError::runtime(err.to_string()))?;

    match cli.command {
        Command::Search(cmd) => search::run(&searcher, cmd, cli.format).await,
        Command::Fetch(cmd) => fetch::run(&searcher, cmd, cli.format).await,
        Command::Engines(cmd) => engines::run_engines(&searcher, cmd, cli.format),
        Command::Probe(cmd) => engines::run_probe(&searcher, profile, cmd, cli.format).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_command_flags() {
        let cli = Cli::try_parse_from([
            "rsearch",
            "--profile",
            "full",
            "--format",
            "json",
            "search",
            "rust",
            "tokio",
            "-n",
            "5",
            "--engines",
            "wikipedia,github",
            "--strict-engines",
            "--time-range",
            "week",
            "--raw-content",
        ])
        .unwrap();

        assert_eq!(cli.profile.as_deref(), Some("full"));
        assert_eq!(cli.format, OutputFormat::Json);
        match cli.command {
            Command::Search(cmd) => {
                assert_eq!(cmd.query, vec!["rust", "tokio"]);
                assert_eq!(cmd.limit, 5);
                assert_eq!(cmd.engines.as_deref(), Some("wikipedia,github"));
                assert!(cmd.strict_engines);
                assert_eq!(cmd.time_range.as_deref(), Some("week"));
                assert!(cmd.raw_content);
            }
            _ => panic!("expected search subcommand"),
        }
    }

    #[test]
    fn parses_fetch_alias_read_flags() {
        let cli = Cli::try_parse_from([
            "rsearch",
            "read",
            "https://example.com",
            "--mode",
            "text",
            "--max-chars",
            "4000",
            "--offset",
            "100",
            "--query",
            "example",
            "--records",
        ])
        .unwrap();

        match cli.command {
            Command::Fetch(cmd) => {
                assert_eq!(cmd.url, "https://example.com");
                assert_eq!(cmd.mode, FetchMode::Text);
                assert_eq!(cmd.max_chars, 4000);
                assert_eq!(cmd.offset, 100);
                assert_eq!(cmd.query, "example");
                assert!(cmd.records);
            }
            _ => panic!("expected fetch subcommand"),
        }
    }

    #[test]
    fn parses_engines_and_probe_commands() {
        let engines = Cli::try_parse_from(["rsearch", "engines", "--category", "it"]).unwrap();
        match engines.command {
            Command::Engines(cmd) => assert_eq!(cmd.category.as_deref(), Some("it")),
            _ => panic!("expected engines subcommand"),
        }

        let probe = Cli::try_parse_from([
            "rsearch",
            "check-engines",
            "--query",
            "tokio",
            "--timeout",
            "3.5",
            "--concurrency",
            "8",
        ])
        .unwrap();
        match probe.command {
            Command::Probe(cmd) => {
                assert_eq!(cmd.query, "tokio");
                assert_eq!(cmd.timeout, 3.5);
                assert_eq!(cmd.concurrency, 8);
            }
            _ => panic!("expected probe subcommand"),
        }
    }
}
