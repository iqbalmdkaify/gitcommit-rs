use std::path::PathBuf;

use gitcommit_rs::runner::Runner;

fn main() -> anyhow::Result<()> {
    // FIXME: Remove the mock flag
    let _is_default_provided: bool = false;

    // load the config if provided, fallsback to default
    let cfg_path = PathBuf::from("./config.default.toml");

    // Orchestrates everything
    match Runner::run(&cfg_path) {
        Ok(report) => {
            println!("{report:?}");

            Ok(())
        }
        Err(e) => {
            eprintln!("Error: {e:?}");
            std::process::exit(1)
        }
    }
}
