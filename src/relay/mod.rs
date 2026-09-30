/*
 * This layer will mock TUI actions to test the data flow without
 * across DSL without the TUI layer implementation
 */

use anyhow::Context;

use crate::{
    domain::{FileEntry, ReadyState, RestState},
    git_controller::{GitError, exec_add, exec_porcelain, exec_restore},
    notify::watch_for_create_event,
};

// NOTE: Below functions serve as wrapper functions and API for the TUI Layer

/** Will mark the file as <ready> from the list of changed files
- The file has to be in <rest> state for it to invoke
*/
fn on_select(on_file: &FileEntry<RestState>) -> Result<FileEntry<ReadyState>, GitError> {
    exec_add(on_file)
}

/** Will remove the file from <ready> and will return it to <rest> state
 - The file has to be in <ready> state for it to call this function
*/
fn on_remove(on_file: &FileEntry<ReadyState>) -> Result<FileEntry<RestState>, GitError> {
    exec_restore(on_file)
}

// Mocks a TUI selection sequence: list changed files, select the first two,
// then deselect the first. Prompt generation is owned by the Runner.
// WARNING: runs real `git add` / `git restore --staged` on the current repo.
pub struct Relay;

impl Relay {
    pub fn simulate_selection() -> anyhow::Result<()> {
        // list changed files for the UI -> DISPLAY ONLY
        let files = exec_porcelain()?;

        println!("LIST OF FILES:");

        for file in files.iter() {
            println!("{file}");
        }

        // stage the first 2 files
        let [first_file, second_file, ..] = files.as_slice() else {
            anyhow::bail!("mock needs at least 2 changed files, found {}", files.len());
        };

        // FIXME: REMOVE CALL LATER (DEBUG)
        watch_for_create_event();

        let staged_first_file = on_select(first_file)
            .with_context(|| format!("failed to select file: {first_file}"))?;
        let staged_second_file = on_select(second_file)
            .with_context(|| format!("failed to select file: {second_file}"))?;
        println!("\nSTAGED FILES: \n{staged_first_file}\n{staged_second_file}");

        // unstage the first file
        let unstaged_first_file = on_remove(&staged_first_file)
            .with_context(|| format!("failed to restore file: {staged_first_file}"))?;
        println!("\nUNSTAGED FILE: {unstaged_first_file}");

        // TODO: Implement a rollback for the ops failure
        Ok(())
    }
}
