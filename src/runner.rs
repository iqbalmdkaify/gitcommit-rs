#![allow(dead_code, unused, unused_imports)]
use anyhow::{Context, Result};
use std::path::Path;

use crate::domain::{Cfg, Report, Rules};
use crate::git_controller::exec_diff;
use crate::interpreter::{build_rules, interprete_ctx};
use crate::oracle::Oracle;
use crate::parser::parse_config;
use crate::relay::Relay;
use crate::tui::AppState;
pub struct Runner;

impl Runner {
    pub fn run(with_config: &Path) -> Result<Vec<Report>> {
        // NOTE: Parser layer, GET the serialized data from config file
        let cfg: Cfg = parse_config(with_config)
            .with_context(|| format!("Failed to load config from {with_config:?}"))?;

        // build the rule once, when the config is loaded and parsed
        // avoids multiple invocations
        let rules: Rules = build_rules(&cfg);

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

        // NOTE: TUI layer, render the whole program as TUI
        AppState::main().with_context(|| "failed to start tui")?;

        // Oracle Layer
        //         let response = Oracle::run(&cfg, prompt).with_context(|| "failed to send requests")?;
        //
        //         println!("{response:#?}");

        // NOTE: Reporter layer, REPORT the ai token data and metadata
        // FIXME: Mock report for now, GET the token data from Oracle layer

        // multiple reports will be generated during the TUI usage session
        let mut reports: Vec<Report> = Vec::new();

        // The result will be of Ok() type, if the application crashes
        // the app will panic with error message -> forwarded to main
        Ok(reports)
    }
}
