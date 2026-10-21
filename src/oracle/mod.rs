use std::collections::HashMap;
use thiserror::Error;
use ureq::{Agent, config::Config};
mod relay;

use crate::domain::{Cfg, Message, OpenRouterResponse, Prompt, RequestBody};

const ENDPOINT: &str = "https://openrouter.ai/api/v1/chat/completions";

#[derive(Debug, Error)]
pub enum OracleError {
    #[error("ureq api error: {0}")]
    UreqError(#[from] ureq::Error),
    #[error("openrouter api error: {code}")]
    // FIXME: This error is never constructed
    OpenRouterError {
        code: u32,
        message: String,
        metadata: Option<HashMap<String, String>>,
    },
}

fn create_agent_with_cfg(cfg: &Config) -> Agent {
    Agent::new_with_config(cfg.to_owned())
}

pub struct Oracle;

impl Oracle {
    pub fn run(with_app_cfg: &Cfg, content: Prompt) -> Result<OpenRouterResponse, OracleError> {
        let cfg = Config::default();

        let agent = create_agent_with_cfg(&cfg);

        let body = RequestBody {
            model: with_app_cfg.provider.model.clone(),
            temperature: with_app_cfg.provider.temperature,
            messages: vec![Message {
                role: "user".into(),
                content: content.0,
            }],
        };

        let mut response = agent
            .post(ENDPOINT)
            .header("X-Title", "gitcommit-rs")
            .header(
                "HTTP-Referer",
                "https://github.com/iqbalmdkaify/gitcommit-rs",
            )
            .content_type("application/json")
            .header("Authorization", "Bearer <API_KEY>")
            .send_json(&body)?;

        let body: OpenRouterResponse = response.body_mut().read_json()?;

        Ok(body)
    }
}
