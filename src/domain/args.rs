use clap::Parser;

#[derive(Debug, Parser)]
pub struct Args {
    /// start the TUI instead of the CLI
    #[arg(long, default_value_t = false)]
    pub tui: bool,

    /// --config <path> ,use your own TOML config
    #[arg(long, conflicts_with = "load_default")]
    pub config: Option<String>,

    /// load the default config (embedded in the binary)
    #[arg(short = 'l', long, default_value_t = false)]
    pub load_default: bool,

    /// --r <dir> ,folder Git runs in (defaults to current directory)
    #[arg(short = 'r', long, default_value = ".")]
    pub repo_dir: String,
}
