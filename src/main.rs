// Parses command-line arguments, constructs every adapter
// exactly once, packs them into an AppContext, and starts the chosen frontend.

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    /// start the TUI instead of the CLI
    #[arg(long, default_value_t = false)]
    tui: bool,

    /// --config <path> ,use your own TOML config
    #[arg(long, conflicts_with = "load_default")]
    config: Option<String>,

    /// load the default config (embedded in the binary)
    #[arg(short = 'l', long, default_value_t = false)]
    load_default: bool,

    /// --r <dir> ,folder Git runs in (defaults to current directory)
    #[arg(short = 'r', long, default_value = ".")]
    repo_dir: String,
}

fn main() {
    let args = Args::parse();

    println!("{args:?}");

    //     // TODO: Remove the mock flag [NEXT ITERATION]
    //     let _is_default_provided: bool = false;
    //
    //     // load the config if provided, fallsback to default
    //     let cfg_path = PathBuf::from("./config.default.toml");
    //
    //     // Orchestrates everything
    //     Runner::run(&cfg_path)?;
}
