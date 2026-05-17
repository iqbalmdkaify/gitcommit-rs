pub struct Runner;
use crate::reporter::Report;

impl Runner {
    // Associated function -> contructor
    pub fn run(_args: Vec<String>) -> Result<Report, String> {
        Ok(Report {
            message: "Commit Message".to_string(),
            ai_model: "GPT 5.5".to_string(),
            tokens_used: 32,
        })
    }
}
