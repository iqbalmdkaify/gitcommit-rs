use std::ffi::OsStr;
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
    #[error("failed to run git")]
    IoError(#[from] io::Error),
    #[error("problem parsing u8 bytes")]
    Utf8Error(#[from] Utf8Error),
    #[error("git {args} failed: {stderr}")]
    CommandFailed { args: String, stderr: String },
    #[error("unexpected `git status --porcelain` line: {0:?}")]
    MalformedStatusLine(String),
}

fn exec_git<S: AsRef<OsStr>>(args: &[S]) -> Result<Vec<u8>, GitError> {
    let o = Command::new("git").args(args).output()?;

    if !o.status.success() {
        return Err(GitError::CommandFailed {
            args: args
                .iter()
                .map(|a| a.as_ref().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(" "),
            stderr: String::from_utf8_lossy(&o.stderr).trim().to_string(),
        });
    }

    Ok(o.stdout)
}

/** Runs git status --porcelain command on the current workspace */
pub fn exec_porcelain() -> Result<Vec<FileEntry<BaseState>>, GitError> {
    let o = exec_git(&["status", "--porcelain"])?;

    let o = from_utf8(&o)?;

    let o = o
        // split the output into new lines
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(|l| {
            // "XY path": X = index status, Y = worktree status, then one space
            let mut chars = l.chars();
            let (Some(index_status), Some(_worktree_status), Some(' ')) =
                (chars.next(), chars.next(), chars.next())
            else {
                return Err(GitError::MalformedStatusLine(l.to_string()));
            };
            let path = chars.as_str();

            let status = match index_status {
                '?' => 'U',
                c => c,
            };

            Ok(FileEntry::new(&PathBuf::from(path), status))
        })
        .collect::<Result<Vec<_>, GitError>>()?;

    Ok(o)
}

/** Runs git diff --staged */
pub fn exec_diff() -> Result<String, GitError> {
    let o = exec_git(&["diff", "--staged"])?;

    Ok(String::from_utf8_lossy(&o).into_owned())
}

/**
 * Runs git diff --staged --name-only
 * - This function is used to get just the names of staged files
 *   without any formatting
 */
pub fn exec_diff_name_only() -> Result<Vec<String>, GitError> {
    // let mut file_names: Vec<String> = Vec::new();

    let o = exec_git(&["diff", "--staged", "--name-only"])?;

    let o: Vec<String> = from_utf8(&o)?
        .split("\n")
        .map(|l| l.trim().into())
        .collect();

    Ok(o)
}

/** Runs git add on file_name */
pub fn exec_add(on_file: &FileEntry<BaseState>) -> Result<FileEntry<StagedState>, GitError> {
    let _o = exec_git(&[OsStr::new("add"), on_file.path.as_os_str()])?;

    // Returns the new state
    Ok(FileEntry {
        path: on_file.path.clone(),
        status: 'A',
        _state: PhantomData,
    })
}

/** Runs git restore --staged on file_name */
pub fn exec_restore(on_file: &FileEntry<StagedState>) -> Result<FileEntry<BaseState>, GitError> {
    let _o = exec_git(&[
        OsStr::new("restore"),
        OsStr::new("--staged"),
        on_file.path.as_os_str(),
    ])?;

    Ok(FileEntry {
        path: on_file.path.clone(),
        status: 'U',
        _state: PhantomData,
    })
}

// UNIT TESTS
