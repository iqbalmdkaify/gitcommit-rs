#![allow(dead_code)]
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

// NOTE: Shared IR contract types used across layer boundaries.

// 1. Config domain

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

// 2. Git domain

// index and worktree statuses
#[derive(Debug)]
pub struct IndexStatus(pub char);
#[derive(Debug)]
pub struct WorkTreeStatus(pub char);

/** A changed file from `git status --porcelain`.
Staging is tracked at runtime through `is_staged`; nothing in the type
guarantees whether a file is staged, so callers must check it. */
#[derive(Debug)]
pub struct FileEntry {
    pub path: PathBuf,
    pub index_status: IndexStatus,
    pub worktree_status: WorkTreeStatus,
    pub is_staged: bool,
}

impl fmt::Display for FileEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{x}{y} {p}",
            x = self.index_status.0,
            y = self.worktree_status.0,
            p = self.path.display()
        )
    }
}

impl FileEntry {
    pub fn new(path: &Path, index_status: IndexStatus, worktree_status: WorkTreeStatus) -> Self {
        Self {
            path: PathBuf::from(path),
            index_status,
            worktree_status,
            // NOTE: starts as not staged even when index_status shows a staged
            // change (e.g. "M "); only exec_add / exec_restore set it
            is_staged: false,
        }
    }
}

// 3. Interpreter domain
pub struct Prompt(pub String);
pub struct StagedDiff(pub String);
pub struct Rules(pub String);

// 4. Reporter domain
#[derive(Debug)]
pub struct Report {
    pub message: String,
    pub ai_model: String,
    pub tokens_used: u32,
}

// 5. Oracle domain
#[derive(Debug, Deserialize, Serialize)]
pub struct RequestBody {
    pub model: String,
    pub temperature: f64,
    pub messages: Vec<Message>,
}

#[derive(Debug, Deserialize)]
pub struct OpenRouterResponse {
    pub id: String,
    pub model: String,
    pub provider: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    index: u32,
    finish_reason: String,
    native_finish_reason: String,
    message: Message,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Usage {
    prompt_tokens: u32,
    completion_tokens: u32,
    total_tokens: u32,
}

// UNIT TESTS
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn file_entry_displays_both_columns_and_path() {
        let entry = FileEntry::new(
            Path::new("src/main.rs"),
            IndexStatus(' '),
            WorkTreeStatus('M'),
        );

        assert_eq!(entry.to_string(), " M src/main.rs");
    }
}
