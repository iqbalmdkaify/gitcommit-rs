use anyhow::{Context, Result};
use std::path::Path;

use crate::domain::Cfg;
use crate::relay::on_ready;
use crate::{parser::parse_config, reporter::Report};
pub struct Runner;

impl Runner {
    pub fn run(config_file_path: &Path) -> Result<Report> {
        // Parser Layer
        let cfg: Cfg = parse_config(&config_file_path)
            .with_context(|| format!("Failed to load config from {config_file_path:?}"))?;

        // TODO: TUI Layer

        /* Relay Layer
         * - Will mock the actions of the TUI layer
         * - Will ingest the config and will handle calling GitController,
         * and Interpreter
         */
        let _ = on_ready(&cfg);

        // Oracle Layer
        // Reporter Layer
        Ok(Report {
            message: "Commit Message".to_string(),
            ai_model: "GPT 5.5".to_string(),
            tokens_used: 32,
        })
    }
}
