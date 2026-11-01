use std::io;

use thiserror::Error;

// AppError is the Master Error which wraps the domain specific
// errors

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config error")]
    Config(#[from] ConfigError),
}

// Config Infra domain specific error
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to parse config file")]
    CannotDeserialize(#[from] toml::de::Error),
    #[error("failed to read config file")]
    IoError(#[from] io::Error),
}
