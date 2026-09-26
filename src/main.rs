use std::{path::PathBuf, process::Command};

use gitcommit_rs::runner::Runner;

fn main() {
    // FIXME: Remove the mock flag
    let is_default_provided: bool = false;

    // load the config if provided, fallsback to default
    let cfg_path = PathBuf::from("./config.default.toml");

    match Runner::run(&cfg_path) {
        Ok(report) => println!("{report:?}"),
        Err(e) => panic!("ERROR: {e}"),
    };
}
