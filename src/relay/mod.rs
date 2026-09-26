/*
 * This layer will mock TUI actions to test the data flow without
 * across DSL without the TUI layer implementation
 */

use crate::{
    domain::{BaseState, Cfg, FileEntry, StagedState},
    git_controller::{GitError, exec_add, exec_diff, exec_porcelain, exec_restore},
    interpreter::interprete_ctx,
};

/** Will mark the file as <staged> from the list of changed files
- The file has to be in neutral/base state for it to invoke
*/
fn on_select(on_file: &FileEntry<BaseState>) -> FileEntry<StagedState> {
    exec_add(on_file)
}

/** Will remove the file as <staged> and will return it to previous state
 - The file has to be in <staged> state for it to call this function
*/
fn on_remove(on_file: &FileEntry<StagedState>) -> FileEntry<BaseState> {
    exec_restore(on_file)
}

fn generate_prompt(with_config: &Cfg) -> Result<String, GitError> {
    Ok(interprete_ctx(exec_diff()?, with_config))
}

// This function will call 4 functions in seq order for a mock
// list_changed_files[DISPLAY ONLY], on_select, on_remove, interprete_ctx -> Prompt output
// Will call the prompt generation function in the background
// Lazy execute
pub fn on_ready(with_config: &Cfg) -> Result<(), GitError> {
    // list changed files for the UI -> DISPLAY ONLY
    let files = exec_porcelain()?;

    println!("LIST OF FILES:");

    for file in files.iter() {
        println!("{file}");
    }

    // stage the first 2 files
    let first_file: &FileEntry<BaseState> = files.get(0).unwrap();
    let second_file: &FileEntry<BaseState> = files.get(1).unwrap();

    let staged_first_file = on_select(first_file);
    let staged_second_file = on_select(second_file);
    println!("\nSTAGED FILES: \n{staged_first_file}\n{staged_second_file}");

    // unstage the first file
    let unstaged_first_file = on_remove(&staged_first_file);
    println!("\nUNSTAGED FILE: {unstaged_first_file}");

    // create the prompt
    let prompt = generate_prompt(with_config)?;
    println!("\n{prompt}");

    Ok(())
}
