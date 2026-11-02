use std::{io, str::Utf8Error};

use thiserror::Error;

// AppError is the Master Error which wraps the domain specific
// errors

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config error")]
    Config(#[from] ConfigError),
    #[error("git error")]
    Git(#[from] GitError),
}

// Config Infra domain specific error
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to parse config file")]
    CannotDeserialize(#[from] toml::de::Error),
    #[error("failed to read config file")]
    IoError(#[from] io::Error),
}

// Git Infra domain specific error
#[derive(Debug, Error)]
pub enum GitError {
    #[error("failed to run git")]
    IoError(#[from] io::Error),
    #[error("git output was not valid UTF-8: {0}")]
    Utf8Error(#[from] Utf8Error),
    #[error("git {args} failed: {stderr}")]
    CommandFailed { args: String, stderr: String },
    #[error("unexpected `git status --porcelain` line: {0:?}")]
    MalformedStatusLine(String),
}
