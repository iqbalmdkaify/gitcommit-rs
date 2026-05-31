#![allow(dead_code)]

use commit_cli::runner::Runner;

fn main() {
    // collect CLI args from the OS
    let args: Vec<String> = std::env::args().collect();

    let args: Vec<&str> = args.iter().map(|x| x.as_str()).collect();
    println!("args: {args:#?}");

    match Runner::run(args) {
        Ok(report) => println!("{report:?}"),
        Err(e) => panic!("ERROR: {e}"),
    };
}
