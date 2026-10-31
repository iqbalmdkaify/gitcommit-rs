use thiserror::Error;

// Each error variant will have a vendor which later can be used for debugging
// in order to see which crate actually caught the error e.g. toml or io

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config error: at {at} - {reason}, reported by: {vendor}")]
    ConfigError {
        at: String,
        reason: String,
        vendor: String,
    },
}
