use std::path::PathBuf;

// view states and intents
use crate::{domain::file_entry::FileEntry, reporter::Report};

/** What the presentation layer should render next; produced by the controller */
#[non_exhaustive]
pub enum ViewState {
    /** No config loaded yet; `error_msg` holds why the last attempt failed */
    NeedConfig { error_msg: Option<String> },

    /** Changed files to pick from; `notice` is a one-off hint (e.g. "nothing staged") */
    FileList {
        entries: Vec<FileEntry>,

        // indices into `entries`
        selected: Vec<usize>,
        notice: Option<String>,
    },

    /** Long-running work in progress (e.g. waiting on the Oracle); only quit is allowed */
    Busy { label: String },

    /** Generated commit message, plus any rule-check warnings */
    Message {
        commit_message: Option<String>,
        warnings: Option<String>,
    },

    /** Session finished; `summary` is printed after the UI exits */
    Done { summary: Report },
}

/** What the user asked for; sent by the presentation layer to the controller */
#[non_exhaustive]
pub enum Intent {
    /** Load the config file at `path` */
    ChooseConfig { path: PathBuf },

    /** Load the config embedded in the binary */
    UseDefaultConfig,

    /** Toggle the file at index `selected` in `ViewState::FileList.entries` */
    Select { selected: usize },

    /** Finish selecting: stage the selected files and generate the message */
    Confirm,

    /** Re-read the changed files from git */
    Refresh,

    /** Leave the app; while Busy, cancels and rolls back staging */
    Quit,

    /** Copy the generated message to the clipboard */
    Copy,

    /** Commit with the generated message (v2, replaces Copy) */
    Commit,
}
