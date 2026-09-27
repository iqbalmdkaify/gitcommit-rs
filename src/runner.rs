use anyhow::{Context, Result};
use std::path::Path;

use crate::domain::Cfg;
use crate::relay::on_ready;
use crate::{parser::parse_config, reporter::Report};
pub struct Runner;

impl Runner {
    pub fn run(with_config: &Path) -> Result<Report> {
        // Parser Layer
        let cfg: Cfg = parse_config(with_config)
            .with_context(|| format!("Failed to load config from {with_config:?}"))?;

        // TODO: TUI Layer

        /* Relay Layer
         * - Will mock the actions of the TUI layer
         * - Will ingest the config and will handle calling GitController,
         * and Interpreter
         */
        let prompt = on_ready(&cfg).with_context(|| "failed to mock sequence")?;

        println!("{prompt}");

        // Oracle Layer
        // Reporter Layer
        // FIXME: Mock report for now
        Ok(Report {
            message: "Commit Message".to_string(),
            ai_model: "GPT 5.5".to_string(),
            tokens_used: 32,
        })
    }
}
