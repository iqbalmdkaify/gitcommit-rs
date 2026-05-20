#![allow(dead_code)]
/*
* Here lives the IR Contract types which are partially owned
* by layer/stages.
* Or IR types which crosses boundary between layers.
*/

// NOTE: shared use: Parser, InputValidator, and Interpreter
pub struct CLIArgs(pub Vec<String>);

impl CLIArgs {
    pub fn new(args: Vec<&str>) -> Self {
        Self(args.into_iter().map(|x| x.to_string()).collect())
    }
}
