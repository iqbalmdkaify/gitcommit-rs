#![allow(dead_code)]
use serde::Deserialize;

// NOTE: Shared IR contract types used across layer boundaries.

#[derive(Deserialize)]
pub struct Cfg {
    commit: Commit,
    provider: Provider,
    output: Output,
}

#[derive(Deserialize)]
struct Commit {
    scope_required: bool,
    max_subject_length: Option<u32>,
    max_body_length: Option<u32>,
    include_file_names: bool,
    include_author: bool,
    detail_level: String,
    style: CommitStyle,
}

#[derive(Deserialize)]
struct CommitStyle {
    type_prefix: bool,
    allowed_types: Vec<String>,
    capitalize_subject: bool,
    use_imperative_mood: bool,
}

#[derive(Deserialize)]
struct Provider {
    name: String,
    model: String,
    // api_key_env = "OPENROUTER_API_KEY"   # read from env var, will be injected
    temperature: f64,
}

#[derive(Deserialize)]
struct Output {
    show_diff_preview: bool,
    require_confirmation: Option<bool>,
}

// TODO: Fix the current file types

pub struct GitInfo {}

impl GitInfo {}
