#![allow(dead_code)]
use std::path::PathBuf;

// Shared IR contract types used across layer boundaries.

// shared use: Parser, InputValidator
pub struct Args(pub Vec<String>);

impl Args {
    pub fn new(args: Vec<&str>) -> Self {
        Self(args.into_iter().map(|x| x.to_string()).collect())
    }
}

// shared use: InputValidator and Interpreter
#[derive(Debug)]
pub enum Flag {
    FileMode(String),
    DirMode(String),
}

#[derive(Debug)]
pub struct CommandLineData {
    pub files: Vec<PathBuf>,
    pub flag: Flag,
    /* INFO:
     * model info will be implemented
     * at a later version
     */
}

impl CommandLineData {
    pub fn new(files: &Vec<PathBuf>, flag: &str) -> Self {
        Self {
            files: files.to_owned(),
            flag: if flag == "-d" {
                Flag::FileMode(flag.to_string())
            } else {
                Flag::DirMode(flag.to_string())
            },
        }
    }
}
