#![allow(dead_code, unused, unused_imports)]
use anyhow::{Context, Result};
use std::path::Path;

use crate::domain::{Cfg, Report, Rules};
use crate::git_controller::exec_diff;
use crate::interpreter::{build_rules, interprete_ctx};
use crate::oracle::Oracle;
use crate::parser::parse_config;
use crate::relay::Relay;
pub struct Runner;

impl Runner {
    pub fn run(with_config: &Path) -> Result<Report> {
        // Parser Layer
        let cfg: Cfg = parse_config(with_config)
            .with_context(|| format!("Failed to load config from {with_config:?}"))?;

        // build the rule once, when the config is loaded and parsed
        // avoids multiple invocations
        let rules: Rules = build_rules(&cfg);
        // TODO: TUI Layer

        /* Relay Layer
         * - Will mock the selection actions of the TUI layer (stage / unstage)
         * - Diff and prompt generation stay here in the Runner, so they
         *   survive when the TUI replaces the Relay
         */
        //         Relay::simulate_selection().with_context(|| "failed to mock selection")?;
        //
        let diff = exec_diff().with_context(|| "failed to get diff")?;
        let prompt = interprete_ctx(diff.0, &rules.0);

        //         println!("{}", prompt.0);

        // Oracle Layer
        let response = Oracle::run(&cfg, prompt).with_context(|| "failed to send requests")?;

        println!("{response:#?}");

        // Reporter Layer
        // FIXME: Mock report for now
        Ok(Report {
            message: "Commit Message".to_string(),
            ai_model: "GPT 5.5".to_string(),
            tokens_used: 32,
        })
    }
}
