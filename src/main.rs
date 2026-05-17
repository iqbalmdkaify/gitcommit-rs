#![allow(dead_code)]

use commit_cli::runner::Runner;

fn main() {
    // GET CLI args from stdin
    let args: Vec<String> = std::env::args().collect();
    println!("args: {args:#?}");

    // Runner (orchestrating everything)
    match Runner::run(args) {
        Ok(report) => println!("{report:?}"),
        Err(e) => eprintln!("ERROR: {e}"),
    };
    println!("Hello, world!");
}
