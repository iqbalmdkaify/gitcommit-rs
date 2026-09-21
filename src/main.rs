#![allow(dead_code)]

use std::path::PathBuf;

use gitcommit_rs::runner::Runner;

fn main() {
    // FIXME: Remove
    let is_default_provided: bool = false;

    // load the config if provided, fallsback to default
    let cfg_path = PathBuf::from("../config.default.toml");

    // let args: Vec<&str> = args.iter().map(|x| x.as_str()).collect();
    // println!("args: {args:#?}");

    match Runner::run(&cfg_path) {
        Ok(report) => println!("{report:?}"),
        Err(e) => panic!("ERROR: {e}"),
    };
}
