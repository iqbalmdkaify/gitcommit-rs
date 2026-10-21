use std::path::PathBuf;

use gitcommit_rs::runner::Runner;

fn main() -> anyhow::Result<()> {
    // TODO: Remove the mock flag [NEXT ITERATION]
    let _is_default_provided: bool = false;

    // load the config if provided, fallsback to default
    let cfg_path = PathBuf::from("./config.default.toml");

    // Orchestrates everything
    Runner::run(&cfg_path)?;

    Ok(())
}
