use std::path::PathBuf;

use crate::{
    domain::{diff::StagedDiff, error::AppError, file_entry::FileEntry},
    ports::SuperPort,
};

pub trait Git: SuperPort {
    fn staged_paths(&self) -> Result<Vec<PathBuf>, AppError>;
    fn list_changes(&self) -> Result<Vec<FileEntry>, AppError>;
    fn stage(&self, paths: &FileEntry) -> Result<FileEntry, AppError>;
    fn unstage(&self, paths: &FileEntry) -> Result<FileEntry, AppError>;
    fn staged_diff(&self) -> Result<StagedDiff, AppError>;
}
