use std::marker::PhantomData;
use std::{ffi::OsStr, path::PathBuf, process::Command, str::from_utf8};

use crate::{
    domain::{
        diff::StagedDiff,
        error::{AppError, GitError},
        file_entry::{FileEntry, IndexStatus, WorkTreeStatus},
    },
    ports::{SuperPort, WhichAdapter, git::Git},
};

/** Typestate: placeholder repo with no path yet. `Git` is not implemented
for this state, so no git command can run before the repo is validated. */
pub struct InitMode;

/** Typestate: path resolved to the repo root via `resolve_path`, so it is a
real git repo. Only this state implements `Git`. */
pub struct ReadyMode;

pub struct GitRepo<State> {
    path_to_repo: PathBuf,
    _state: PhantomData<State>,
}

impl SuperPort for GitRepo<InitMode> {
    fn which_port(&self) -> WhichAdapter {
        WhichAdapter::Git
    }
}

impl SuperPort for GitRepo<ReadyMode> {
    fn which_port(&self) -> WhichAdapter {
        WhichAdapter::Git
    }
}

impl GitRepo<InitMode> {
    /** Creates a placeholder repo with an empty path and no validation, for
    registering the Git adapter before the repo location is known. It cannot
    run git commands; use `GitRepo::<ReadyMode>::init` to get a usable repo. */
    pub fn init() -> Self {
        Self {
            path_to_repo: PathBuf::new(),
            _state: PhantomData,
        }
    }
}

impl GitRepo<ReadyMode> {
    fn exec_git<S: AsRef<OsStr>>(&self, args: &[S]) -> Result<Vec<u8>, GitError> {
        let mut full: Vec<&OsStr> = vec![OsStr::new("-C"), self.path_to_repo.as_os_str()];

        full.extend(args.iter().map(|a| a.as_ref()));

        run_git(&full)
    }

    /** Resolves `path` (repo root or any subdirectory) to the repository's
    top-level directory via `git rev-parse --show-toplevel`, so every git call
    runs against one stable root. Fails if `path` is not inside a git repo. */
    fn resolve_path(path: String) -> Result<PathBuf, AppError> {
        let o = run_git(&["-C", &path, "rev-parse", "--show-toplevel"])?;

        let o: PathBuf = from_utf8(&o)
            .map_err(|e| GitError::Utf8Error(e))?
            .trim()
            .into();

        Ok(o)
    }

    /** Opens the repo at `path_to_repo` (root or any subdirectory) and stores
    its top-level directory. The only way to get a `ReadyMode` repo, so every
    `Git` call is guaranteed to target a real repository.
    Fails with `GitError::CommandFailed` if the path is not inside a git repo. */
    pub fn init(path_to_repo: String) -> Result<Self, AppError> {
        Ok(Self {
            path_to_repo: Self::resolve_path(path_to_repo)?,
            _state: PhantomData,
        })
    }
}

impl Git for GitRepo<ReadyMode> {
    /** Runs `git status --porcelain=v1 -z --untracked-files=all` command
    on the current workspace */
    fn list_changes(&self) -> Result<Vec<FileEntry>, AppError> {
        let o = self.exec_git(&["status", "--porcelain=v1", "-z", "--untracked-files=all"])?;

        let o = from_utf8(&o).map_err(|e| GitError::Utf8Error(e))?;

        // -z: records are NUL-terminated, paths are unquoted
        let mut records = o.split('\0').filter(|r| !r.is_empty());
        let mut entries = Vec::new();

        while let Some(record) = records.next() {
            let entry = parse_status_line(record)?;

            // -z puts the rename/copy source in its own record after the entry;
            // consume it so it isn't parsed as a status line
            if matches!(entry.index_status.0, 'R' | 'C') {
                // the second part "old_name.txt" gets dropped
                records.next();
            }

            // only the first part "new_name.txt" gets inserted into entry
            entries.push(entry);
        }

        Ok(entries)
    }

    /** Runs git add on file_name */
    fn stage(&self, file: &FileEntry) -> Result<FileEntry, AppError> {
        let _o = self.exec_git(&[OsStr::new("add"), file.path.as_os_str()])?;

        let (index_status, worktree_status, is_staged) =
            status_transition(file.index_status.0, file.worktree_status.0, "add".into());

        // Returns the entry with its post-add status from the transition table
        Ok(FileEntry {
            path: file.path.clone(),
            index_status,
            worktree_status,
            is_staged,
        })
    }

    /** Runs git diff --staged */
    fn staged_diff(&self) -> Result<StagedDiff, AppError> {
        let o = self.exec_git(&["diff", "--staged"])?;

        Ok(StagedDiff(String::from_utf8_lossy(&o).into_owned()))
    }

    /**
     * Runs git diff --staged --name-only
     * - This function is used to get just the names of staged files
     *   without any formatting
     */
    fn staged_paths(&self) -> Result<Vec<PathBuf>, AppError> {
        let o = self.exec_git(&["diff", "--staged", "--name-only"])?;

        let o: Vec<PathBuf> = from_utf8(&o)
            .map_err(|e| GitError::Utf8Error(e))?
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.trim().into())
            .collect();

        Ok(o)
    }

    /** Runs git restore --staged on file_name */
    fn unstage(&self, on_file: &FileEntry) -> Result<FileEntry, AppError> {
        let _o = self.exec_git(&[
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
}

// The old free exec_git, renamed; the only place that spawns `git`
fn run_git<S: AsRef<OsStr>>(args: &[S]) -> Result<Vec<u8>, GitError> {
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
        match run_git(&["definitely-not-a-git-command"]) {
            Err(GitError::CommandFailed { args, stderr }) => {
                assert_eq!(args, "definitely-not-a-git-command");
                assert!(!stderr.is_empty(), "stderr should explain the failure");
            }
            other => panic!("expected CommandFailed, got {other:?}"),
        }
    }

    // MOCK REPO TESTS
    // Each test builds its own repo from scripts/mock-repo.sh in a unique temp
    // dir, so tests can run in parallel and never touch this project's index.

    use std::path::Path;

    struct MockRepo {
        dir: PathBuf,
        git: GitRepo<ReadyMode>,
    }

    impl MockRepo {
        fn new(test_name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("gitcommit-rs-{test_name}-{}", std::process::id()));
            let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/mock-repo.sh");

            let o = Command::new("bash")
                .arg(&script)
                .arg(&dir)
                .output()
                .expect("failed to run mock-repo.sh");

            assert!(
                o.status.success(),
                "mock-repo.sh failed: {}",
                String::from_utf8_lossy(&o.stderr)
            );

            let git = GitRepo::<ReadyMode>::init(dir.to_string_lossy().into_owned())
                .unwrap_or_else(|e| panic!("mock repo should be a git repo: {e:?}"));

            Self { dir, git }
        }

        /** Raw status straight from git, independent of `list_changes` parsing */
        fn raw_status(&self) -> Vec<u8> {
            run_git(&[
                OsStr::new("-C"),
                self.dir.as_os_str(),
                OsStr::new("status"),
                OsStr::new("--porcelain=v1"),
                OsStr::new("-z"),
                OsStr::new("--untracked-files=all"),
            ])
            .expect("git status failed")
        }
    }

    // NOTE: cleanup, removes the mock repo
    impl Drop for MockRepo {
        fn drop(&mut self) {
            let tmp = std::env::temp_dir();
            let ours = self.dir.is_absolute()
                && self.dir.parent() == Some(tmp.as_path())
                && self
                    .dir
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("gitcommit-rs-"));
            if ours {
                if let Err(e) = std::fs::remove_dir_all(&self.dir) {
                    eprintln!("failed to remove mock repo {}: {e}", self.dir.display());
                }
            } else {
                eprintln!(
                    "refusing to remove {}: not a gitcommit-rs temp dir",
                    self.dir.display()
                );
            }
        }
    }

    /** finds the entry from list of changes (paths) else panics */
    fn find<'a>(changes: &'a [FileEntry], path: &str) -> &'a FileEntry {
        changes
            .iter()
            .find(|f| f.path == Path::new(path))
            .unwrap_or_else(|| {
                let listed: Vec<String> = changes.iter().map(|f| f.to_string()).collect();
                panic!("{path:?} not in list_changes: {listed:#?}")
            })
    }

    fn assert_status(repo: &MockRepo, path: &str, want_x: char, want_y: char) {
        let changes = repo.git.list_changes().expect("list_changes failed");
        let entry = find(&changes, path);

        assert_eq!(
            (entry.index_status.0, entry.worktree_status.0),
            (want_x, want_y),
            "{path:?}"
        );
    }

    #[test]
    fn mock_lists_modified_file() {
        let repo = MockRepo::new("modified");
        assert_status(&repo, "src/main.rs", ' ', 'M');
    }

    #[test]
    fn mock_lists_already_staged_file() {
        let repo = MockRepo::new("already-staged");
        assert_status(&repo, "src/lib.rs", 'M', ' ');

        let staged = repo.git.staged_paths().expect("staged_paths failed");
        assert!(staged.contains(&PathBuf::from("src/lib.rs")), "{staged:?}");
    }

    #[test]
    fn mock_lists_deleted_file() {
        let repo = MockRepo::new("deleted");
        assert_status(&repo, "obsolete.txt", ' ', 'D');
    }

    #[test]
    fn mock_lists_renamed_file_under_new_path() {
        let repo = MockRepo::new("renamed");
        assert_status(&repo, "docs/new_name.md", 'R', ' ');

        let changes = repo.git.list_changes().expect("list_changes failed");
        assert!(
            changes
                .iter()
                .all(|f| !f.path.to_string_lossy().contains(" -> ")),
            "rename must not leak `old -> new` into the path"
        );
    }

    #[test]
    fn mock_lists_untracked_file() {
        let repo = MockRepo::new("untracked");
        assert_status(&repo, "notes.txt", '?', '?');
    }

    #[test]
    fn mock_lists_path_with_spaces_unquoted() {
        let repo = MockRepo::new("spaces");
        assert_status(&repo, "with space/file name.txt", '?', '?');
    }

    #[test]
    fn mock_lists_lockfile_as_modified() {
        // Excluding lockfiles is the diff budget's job; the adapter must still list it
        let repo = MockRepo::new("lockfile");
        assert_status(&repo, "Cargo.lock", ' ', 'M');
    }

    #[test]
    fn mock_stages_binary_file() {
        let repo = MockRepo::new("binary");
        assert_status(&repo, "logo.bin", '?', '?');

        let changes = repo.git.list_changes().expect("list_changes failed");
        repo.git
            .stage(find(&changes, "logo.bin"))
            .expect("stage failed");

        let diff = repo.git.staged_diff().expect("staged_diff failed");
        assert!(
            diff.0
                .contains("Binary files /dev/null and b/logo.bin differ"),
            "binary diff should be a one-line marker, not raw bytes"
        );
    }

    #[test]
    fn mock_stages_big_file_without_truncation() {
        let repo = MockRepo::new("big-file");
        assert_status(&repo, "src/big.rs", '?', '?');

        let changes = repo.git.list_changes().expect("list_changes failed");
        repo.git
            .stage(find(&changes, "src/big.rs"))
            .expect("stage failed");

        let diff = repo.git.staged_diff().expect("staged_diff failed");
        assert!(diff.0.contains("let value_1 = 1;"));
        assert!(diff.0.contains("let value_4000 = 4000;"));
    }

    #[test]
    fn stage_then_unstage_restores_original_state() {
        let repo = MockRepo::new("roundtrip");
        let before = repo.raw_status();

        // one of each unstaged kind: modified, untracked, deleted
        for path in ["src/main.rs", "notes.txt", "obsolete.txt"] {
            let changes = repo.git.list_changes().expect("list_changes failed");
            let staged = repo
                .git
                .stage(find(&changes, path))
                .unwrap_or_else(|e| panic!("stage {path:?}: {e:?}"));
            assert!(staged.is_staged, "{path:?} should be staged");

            let unstaged = repo
                .git
                .unstage(&staged)
                .unwrap_or_else(|e| panic!("unstage {path:?}: {e:?}"));
            assert!(!unstaged.is_staged, "{path:?} should be unstaged");
        }

        assert_eq!(
            String::from_utf8_lossy(&repo.raw_status()),
            String::from_utf8_lossy(&before),
        );
    }

    #[test]
    fn init_outside_git_repo_returns_command_failed() {
        let dir =
            std::env::temp_dir().join(format!("gitcommit-rs-not-a-repo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("failed to create temp dir");

        let result = GitRepo::<ReadyMode>::init(dir.to_string_lossy().into_owned());
        let _ = std::fs::remove_dir_all(&dir);

        match result {
            Err(AppError::Git(GitError::CommandFailed { stderr, .. })) => {
                assert!(stderr.contains("not a git repository"), "{stderr}");
            }
            Err(other) => panic!("expected GitError::CommandFailed, got {other:?}"),
            Ok(_) => panic!("expected an error for a non-git directory"),
        }
    }
}
