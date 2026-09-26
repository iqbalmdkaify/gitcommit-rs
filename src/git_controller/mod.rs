use std::io;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::process::Command;
use std::str::{Utf8Error, from_utf8};
use thiserror::Error;

use crate::domain::{BaseState, FileEntry, StagedState};

#[derive(Debug, Error)]
pub enum GitError {
    #[error("not a git repository: {0}")]
    NotAGitRepo(String),
    #[error("problem running the command: {0}")]
    IoError(#[from] io::Error),
    #[error("problem parsing u8 bytes")]
    Utf8Error(#[from] Utf8Error),
}

/** Runs git status --porcelain command on the current workspace */
pub fn exec_porcelain() -> Result<Vec<FileEntry<BaseState>>, GitError> {
    let cmd = Command::new("git")
        .args(["status", "--porcelain"])
        .output()?;

    let o = from_utf8(&cmd.stdout)?;

    let o = o
        // split the output into new lines
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| {
            let l: String = l.trim().into(); // trim whitespaces

            // dbg!(&l);
            // M Cargo.lock -> get path and the status
            let (status, path) = l.split_at(2);

            // return it as FileEntry
            FileEntry::new(&PathBuf::from(path.trim()), {
                match status {
                    "??" => 'U',
                    _ => status.chars().next().unwrap(),
                }
            })
        })
        .collect::<Vec<FileEntry<BaseState>>>();

    Ok(o)
}

/** Runs git diff --staged */
pub fn exec_diff() -> Result<String, GitError> {
    let cmd = Command::new("git").args(["diff", "--staged"]).output()?;

    let o = from_utf8(&cmd.stdout)?;

    Ok(o.into())
}

/**
 * Runs git diff --staged --name-only
 * - This function is used to get just the names of staged files
 * without any formatting
 */
pub fn exec_diff_name_only() -> Result<Vec<String>, GitError> {
    // let mut file_names: Vec<String> = Vec::new();

    let cmd = Command::new("git")
        .args(["diff", "--staged", "--name-only"])
        .output()?;

    let o: Vec<String> = from_utf8(&cmd.stdout)?
        .split("\n")
        .map(|l| l.trim().into())
        .collect();

    Ok(o)
}

/** Runs git add on file_name */
pub fn exec_add(on_file: &FileEntry<BaseState>) -> FileEntry<StagedState> {
    let git_stage_command = Command::new("git")
        .args(["add", &on_file.path.to_str().unwrap()])
        .output();

    match git_stage_command {
        Ok(_) => {}
        Err(e) => eprintln!("git add error: {e}"),
    };

    // Returns the new state
    FileEntry {
        path: on_file.path.clone(),
        status: 'A',
        _state: PhantomData,
    }
}

/** Runs git restore --staged on file_name */
pub fn exec_restore(on_file: &FileEntry<StagedState>) -> FileEntry<BaseState> {
    let git_unstage_command = Command::new("git")
        .args(["restore", "--staged", &on_file.path.to_str().unwrap()])
        .output();

    match git_unstage_command {
        Ok(_) => {}
        Err(e) => eprintln!("on_remove error: {e}"),
    };

    FileEntry {
        path: on_file.path.clone(),
        status: 'U',
        _state: PhantomData,
    }
}

// UNIT TESTS
