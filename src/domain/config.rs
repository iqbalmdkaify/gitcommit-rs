use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetailLevel {
    Minimal,
    Standard,
    Detailed,
}

#[derive(Deserialize, Debug)]
pub struct Cfg {
    pub commit: Commit,
    pub provider: Provider,
    pub output: Output,
}

#[derive(Deserialize, Debug)]
pub struct Commit {
    pub scope_required: bool,
    pub max_subject_length: Option<u32>,
    pub max_body_length: Option<u32>,
    pub include_file_names: bool,
    pub include_author: bool,
    pub detail_level: DetailLevel,
    pub style: CommitStyle,
}

#[derive(Deserialize, Debug)]
pub struct CommitStyle {
    pub type_prefix: bool,
    pub allowed_types: Vec<String>,
    pub capitalize_subject: bool,
    pub use_imperative_mood: bool,
}

#[derive(Deserialize, Debug)]
pub struct Provider {
    pub name: String,
    pub model: String,
    // api_key_env = "OPENROUTER_API_KEY"   # read from env var, will be injected
    pub temperature: f64,
}

#[derive(Deserialize, Debug)]
pub struct Output {
    pub show_diff_preview: bool,
    pub require_confirmation: Option<bool>,
}

pub enum CfgChoice {
    ChooseCfg { path: PathBuf },
    UseDefaultCfg,
}
