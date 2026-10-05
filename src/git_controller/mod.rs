use std::ffi::OsStr;
use std::io;
use std::path::PathBuf;
use std::process::Command;
use std::str::{Utf8Error, from_utf8};
use thiserror::Error;

use crate::domain::{FileEntry, IndexStatus, StagedDiff, WorkTreeStatus};

#[derive(Debug, Error)]
pub enum GitError {
    #[error("failed to run git")]
    IoError(#[from] io::Error),
    #[error("git output was not valid UTF-8: {0}")]
    Utf8Error(#[from] Utf8Error),
    #[error("git {args} failed: {stderr}")]
    CommandFailed { args: String, stderr: String },
    #[error("unexpected `git status --porcelain` line: {0:?}")]
    MalformedStatusLine(String),
}

/** Predicts the (index, worktree) status and `is_staged` flag after
`add` / `restore --staged`, so the entry can be updated without re-running
`git status` */
fn status_transition(
    index_status: char,
    worktree_status: char,
    op: String,
) -> (IndexStatus, WorkTreeStatus, bool) {
    match (index_status, worktree_status, op.as_str()) {
        // "exec_add" transitions
        ('?', '?', "add") => (IndexStatus('A'), WorkTreeStatus(' '), true),
        (' ', 'M', "add") => (IndexStatus('M'), WorkTreeStatus(' '), true),
        ('M', 'M', "add") => (IndexStatus('M'), WorkTreeStatus(' '), true),
        (' ', 'D', "add") => (IndexStatus('D'), WorkTreeStatus(' '), true),
        ('A', 'M', "add") => (IndexStatus('A'), WorkTreeStatus(' '), true),
        ('R', 'M', "add") => (IndexStatus('R'), WorkTreeStatus(' '), true),
        ('C', 'M', "add") => (IndexStatus('C'), WorkTreeStatus(' '), true),
        // staged modification, then deleted on disk: the deletion wins
        ('M', 'D', "add") => (IndexStatus('D'), WorkTreeStatus(' '), true),
        (' ', 'T', "add") => (IndexStatus('T'), WorkTreeStatus(' '), true),

        // "exec_restore --staged" transitions
        ('A', ' ', "restore") => (IndexStatus('?'), WorkTreeStatus('?'), false),
        ('M', ' ', "restore") => (IndexStatus(' '), WorkTreeStatus('M'), false),
        ('D', ' ', "restore") => (IndexStatus(' '), WorkTreeStatus('D'), false),
        ('R', ' ', "restore") => (IndexStatus('?'), WorkTreeStatus('?'), false),
        ('C', ' ', "restore") => (IndexStatus('?'), WorkTreeStatus('?'), false),
        // partially staged: unstaging keeps the worktree change
        ('M', 'M', "restore") => (IndexStatus(' '), WorkTreeStatus('M'), false),

        // fallback: unrecognized combination, pass through unchanged
        (i, w, _) => (IndexStatus(i), WorkTreeStatus(w), i != ' ' && i != '?'),
    }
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
pub fn exec_porcelain() -> Result<Vec<FileEntry>, GitError> {
    let o = exec_git(&["status", "--porcelain"])?;

    let o = from_utf8(&o)?;

    let o = o
        // split the output into new lines
        .split("\n")
        .filter(|l| !l.is_empty())
        .map(parse_status_line)
        .collect::<Result<Vec<_>, GitError>>()?;

    Ok(o)
}

// Kept separate from exec_porcelain so the parsing can be tested without running git
fn parse_status_line(l: &str) -> Result<FileEntry, GitError> {
    // "XY path": X = index status, Y = worktree status, then one space
    let mut chars = l.chars();
    let (Some(index_status), Some(worktree_status), Some(' ')) =
        (chars.next(), chars.next(), chars.next())
    else {
        return Err(GitError::MalformedStatusLine(l.to_string()));
    };
    let path = chars.as_str();

    Ok(FileEntry::new(
        &PathBuf::from(path),
        IndexStatus(index_status),
        WorkTreeStatus(worktree_status),
    ))
}

/** Runs git diff --staged */
pub fn exec_diff() -> Result<StagedDiff, GitError> {
    let o = exec_git(&["diff", "--staged"])?;

    Ok(StagedDiff(String::from_utf8_lossy(&o).into_owned()))
}

/**
 * Runs git diff --staged --name-only
 * - This function is used to get just the names of staged files
 *   without any formatting
 */
pub fn _exec_diff_name_only() -> Result<Vec<String>, GitError> {
    // let mut file_names: Vec<String> = Vec::new();

    let o = exec_git(&["diff", "--staged", "--name-only"])?;

    let o: Vec<String> = from_utf8(&o)?
        .split("\n")
        .map(|l| l.trim().into())
        .collect();

    Ok(o)
}

/** Runs git add on file_name */
pub fn exec_add(on_file: &FileEntry) -> Result<FileEntry, GitError> {
    let _o = exec_git(&[OsStr::new("add"), on_file.path.as_os_str()])?;

    let (index_status, worktree_status, is_staged) = status_transition(
        on_file.index_status.0,
        on_file.worktree_status.0,
        "add".into(),
    );

    // Returns the entry with its post-add status from the transition table
    Ok(FileEntry {
        path: on_file.path.clone(),
        index_status,
        worktree_status,
        is_staged,
    })
}

/** Runs git restore --staged on file_name */
pub fn exec_restore(on_file: &FileEntry) -> Result<FileEntry, GitError> {
    let _o = exec_git(&[
        OsStr::new("restore"),
        OsStr::new("--staged"),
        on_file.path.as_os_str(),
    ])?;

    let (index_status, worktree_status, is_staged) = status_transition(
        on_file.index_status.0,
        on_file.worktree_status.0,
        "restore".into(),
    );

    // Returns the entry with its post-restore status from the transition table
    Ok(FileEntry {
        path: on_file.path.clone(),
        index_status,
        worktree_status,
        is_staged,
    })
}

// UNIT TESTS
#[cfg(test)]
mod test {
    use super::*;

    type Before = (char, char, &'static str); // (X, Y, op)
    type After = (char, char, bool); // (X, Y, is_staged)

    // Every row was verified against real `git add` / `git restore --staged` output.
    // R/C rows are left out until rename paths are parsed (`old -> new`).
    const VERIFIED_TRANSITIONS: &[(Before, After)] = &[
        // add
        (('?', '?', "add"), ('A', ' ', true)),
        ((' ', 'M', "add"), ('M', ' ', true)),
        (('M', 'M', "add"), ('M', ' ', true)),
        ((' ', 'D', "add"), ('D', ' ', true)),
        (('A', 'M', "add"), ('A', ' ', true)),
        (('M', 'D', "add"), ('D', ' ', true)),
        ((' ', 'T', "add"), ('T', ' ', true)),
        // restore --staged
        (('A', ' ', "restore"), ('?', '?', false)),
        (('M', ' ', "restore"), (' ', 'M', false)),
        (('D', ' ', "restore"), (' ', 'D', false)),
        (('M', 'M', "restore"), (' ', 'M', false)),
    ];

    #[test]
    fn status_transition_matches_git() {
        for &((x, y, op), (want_x, want_y, want_staged)) in VERIFIED_TRANSITIONS {
            let (got_x, got_y, got_staged) = status_transition(x, y, op.into());

            assert_eq!(
                (got_x.0, got_y.0, got_staged),
                (want_x, want_y, want_staged),
                "`{x}{y}` + {op}",
            );
        }
    }

    #[test]
    fn parse_status_line_reads_both_columns_and_path() {
        let cases = [
            ("M  src/domain.rs", 'M', ' ', "src/domain.rs"),
            (" M Cargo.lock", ' ', 'M', "Cargo.lock"),
            ("MM src/runner.rs", 'M', 'M', "src/runner.rs"),
            ("?? README.md", '?', '?', "README.md"),
            // spaces inside or at the start of a path must survive (no trimming)
            (
                "A  dir with spaces/file.txt",
                'A',
                ' ',
                "dir with spaces/file.txt",
            ),
            ("??  notes.txt", '?', '?', " notes.txt"),
        ];

        for (line, x, y, path) in cases {
            let entry = parse_status_line(line).unwrap_or_else(|e| panic!("{line:?}: {e}"));

            assert_eq!(
                (
                    entry.index_status.0,
                    entry.worktree_status.0,
                    entry.path.as_path()
                ),
                (x, y, std::path::Path::new(path)),
                "{line:?}",
            );
        }
    }

    #[test]
    fn parse_status_line_rejects_malformed_lines() {
        for line in ["M", "MM", "MMxpath"] {
            match parse_status_line(line) {
                Err(GitError::MalformedStatusLine(l)) => assert_eq!(l, line),
                other => panic!("{line:?}: expected MalformedStatusLine, got {other:?}"),
            }
        }
    }

    #[test]
    fn exec_git_reports_failed_command_with_stderr() {
        match exec_git(&["definitely-not-a-git-command"]) {
            Err(GitError::CommandFailed { args, stderr }) => {
                assert_eq!(args, "definitely-not-a-git-command");
                assert!(!stderr.is_empty(), "stderr should explain the failure");
            }
            other => panic!("expected CommandFailed, got {other:?}"),
        }
    }
}
