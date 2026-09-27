#![allow(dead_code)]
use std::fmt;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use serde::Deserialize;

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

// File states
#[derive(Debug)]
pub struct BaseState;

#[derive(Debug)]
pub struct StagedState;

// File statuses: "A|M|R|D|C| U (untracked)"
#[derive(Debug)]
pub struct FileEntry<FileState> {
    pub path: PathBuf,
    pub status: char, // DISPLAY ONLY
    pub _state: PhantomData<FileState>,
}

impl fmt::Display for FileEntry<BaseState> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{s} {p}", s = self.status, p = self.path.display())
    }
}

impl fmt::Display for FileEntry<StagedState> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{s} {p}", s = self.status, p = self.path.display())
    }
}

impl FileEntry<BaseState> {
    pub fn new(path: &Path, status: char) -> Self {
        Self {
            path: PathBuf::from(path),
            status,
            _state: PhantomData,
        }
    }
}
