pub struct Runner;
use crate::{
    domain::CLIArgs, input_validator::validate_args, parser::parse_args, reporter::Report,
};

impl Runner {
    // Associated function -> constructor
    pub fn run(args: Vec<&str>) -> Result<Report, String> {
        let input_args: CLIArgs = parse_args(args);

        // sanitized and validated
        let _input_args: CLIArgs = validate_args(input_args)?;

        Ok(Report {
            message: "Commit Message".to_string(),
            ai_model: "GPT 5.5".to_string(),
            tokens_used: 32,
        })
    }
}
