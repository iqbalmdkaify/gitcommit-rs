/*
 * This layer will mock TUI actions to test the data flow without
 * across DSL without the TUI layer implementation
 */

use anyhow::Context;

use crate::{
    domain::{BaseState, Cfg, FileEntry, StagedState},
    git_controller::{GitError, exec_add, exec_diff, exec_porcelain, exec_restore},
    interpreter::interprete_ctx,
};

// NOTE: Below functions serve as wrapper functions and API for the TUI Layer

/** Will mark the file as <staged> from the list of changed files
- The file has to be in neutral/base state for it to invoke
*/
fn on_select(on_file: &FileEntry<BaseState>) -> Result<FileEntry<StagedState>, GitError> {
    exec_add(on_file)
}

/** Will remove the file as <staged> and will return it to previous state
 - The file has to be in <staged> state for it to call this function
*/
fn on_remove(on_file: &FileEntry<StagedState>) -> Result<FileEntry<BaseState>, GitError> {
    exec_restore(on_file)
}

fn generate_prompt(with_config: &Cfg) -> Result<String, GitError> {
    Ok(interprete_ctx(exec_diff()?, with_config))
}

// This function will call 4 functions in seq order for a mock
// list_changed_files[DISPLAY ONLY], on_select, on_remove, interprete_ctx -> Prompt output
// Will call the prompt generation function in the background
// Lazy execute
pub fn on_ready(with_config: &Cfg) -> anyhow::Result<String> {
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

    let staged_first_file =
        on_select(first_file).with_context(|| format!("failed to select file: {first_file}"))?;
    let staged_second_file =
        on_select(second_file).with_context(|| format!("failed to select file: {second_file}"))?;
    println!("\nSTAGED FILES: \n{staged_first_file}\n{staged_second_file}");

    // unstage the first file
    let unstaged_first_file = on_remove(&staged_first_file)
        .with_context(|| format!("failed to restore file: {staged_first_file}"))?;
    println!("\nUNSTAGED FILE: {unstaged_first_file}");

    // TODO: Implement a rollback for the ops failure

    // create the prompt
    let prompt =
        generate_prompt(with_config).with_context(|| "failed to generate prompt".to_string())?;
    println!("\n{prompt}");

    Ok(prompt)
}
