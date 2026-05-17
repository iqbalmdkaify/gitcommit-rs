#[derive(Debug)]
pub struct Report {
    pub message: String,
    pub ai_model: String,
    pub tokens_used: u32,
}
