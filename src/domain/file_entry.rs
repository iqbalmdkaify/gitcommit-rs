use std::{
    fmt,
    path::{Path, PathBuf},
};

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
