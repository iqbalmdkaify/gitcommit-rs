use crate::domain::{Args, CommandLineData, Flag};
use std::{
    fmt,
    io::Error,
    path::{Path, PathBuf},
    process::Command,
};

/* Validation Grammar
*
* Selective Mode:
*
* cargo run -- -f <absolute_path_to_file_1> <absolute_path_to_file_2> ... <absolute_path_to_file_N>
*
* # Supports
* Only files. Each file must be specified as an absolute path.
* Files can belong to different root directories, but git must
* be initialized in each file's root directory.
*
* # Checks
* 1. Args must have <-f> flag specifier
* 2. Every path after the flag specifier must be an absolute path to an existing file
* 3. Git should be initialized in each file's root dir else would panic.
*/

const FILE_FLAG: &str = "-f";

enum ValidationError {
    ArgLenViolation(usize),
    FlagViolation,
    PathViolation(String),
    GitViolation(String),
    FailedExecution,
    DirViolation,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArgLenViolation(arg_len) => write!(
                f,
                "[ARGLEN_VIOLATION]: Invalid number of arguments: expected minimum 2, got {arg_len}"
            ),
            Self::FlagViolation => write!(f, "[FLAG_VIOLATION]: First argument must be -f"),
            Self::PathViolation(path) => write!(
                f,
                "[PATHXST_VIOLATION]: Specified path is either not a file or does not exist for {path}"
            ),
            Self::GitViolation(path) => write!(
                f,
                "[GIT_INIT_VIOLATION]: Git is not initialized in the root dir of {path}"
            ),
            Self::FailedExecution => write!(f, "Failed to execute command!"),
            Self::DirViolation => write!(
                f,
                "[DIR_VIOLATION]: The path provided doesn't have a parent dir"
            ),
        }
    }
}

/// Returns the parent directory of `abs_path`, or `None` if it has no parent.
fn get_parent_dir(abs_path: &Path) -> Option<&Path> {
    abs_path.parent()
}

/// Returns `true` if git is initialized in the directory of `abs_path`, `false` otherwise.
fn is_git_initialized(abs_path: &Path) -> Result<bool, Error> {
    let cmd = Command::new("git")
        .current_dir(abs_path)
        .arg("status")
        .output();

    match cmd {
        Ok(output) => Ok(output.status.success()),
        Err(e) => Err(e),
    }
}

/// Returns `true` if `abs_path` points to an existing file, `false` otherwise.
fn file_exists(abs_path: &Path) -> bool {
    abs_path.is_file()
}

// VALIDATION FUNCTIONS

/// Step 1: Rejects if fewer than 2 args are provided — minimum is "-f" + 1 file.
fn validate_arg_length(args: Args) -> Result<Args, ValidationError> {
    if args.0.len() < 2 {
        return Err(ValidationError::ArgLenViolation(args.0.len()));
    }

    Ok(args)
}

/// Step 2: Rejects if args[0] is not the expected "-f" flag.
fn validate_flag(args: Args) -> Result<Args, ValidationError> {
    if args.0.get(0).unwrap() != FILE_FLAG {
        return Err(ValidationError::FlagViolation);
    }

    Ok(args)
}

/// Step 3: Rejects if any path after the flag does not point to an existing file,
/// or if git is not initialized in that file's parent directory.
fn validate_path(args: Args) -> Result<Args, ValidationError> {
    for path in args.0[1..].iter().map(|x| x.as_ref()) {
        if !file_exists(&path) {
            return Err(ValidationError::PathViolation(
                path.to_string_lossy().to_string(),
            ));
        }

        if get_parent_dir(path).is_none() {
            return Err(ValidationError::DirViolation);
        }

        let path = get_parent_dir(path).unwrap();

        // check if .git is present in the file's parent directory
        match is_git_initialized(path.as_ref()) {
            Ok(true) => {}
            Ok(false) => {
                return Err(ValidationError::GitViolation(String::from(
                    path.to_str().unwrap(),
                )));
            }
            Err(_) => {
                return Err(ValidationError::FailedExecution);
            }
        };
    }

    Ok(args)
}

/// Runs all validation steps in sequence and returns a `CommandLineData` on success.
/// Validation order: arg length → flag → file existence + git init.
pub fn build_command_line_data(args: Args) -> Result<CommandLineData, String> {
    let validated_args = validate_arg_length(args)
        .and_then(|args| validate_flag(args))
        .and_then(|args| validate_path(args));

    match validated_args {
        Err(e) => {
            return Err(e.to_string());
        }
        Ok(args) => {
            let files: Vec<PathBuf> = args.0[1..].into_iter().map(|x| x.into()).collect();

            Ok(CommandLineData::new(
                &files,
                Flag::FileMode(FILE_FLAG.to_string()),
            ))
        }
    }
}

// UNIT TESTS
#[cfg(test)]
mod test {
    use super::*;

    mod length_check {
        use super::*;

        #[test]
        fn rejects_insufficient_arg_count() {
            let below_minimum_args: Vec<&str> = vec!["."];
            let empty_args: Vec<&str> = Vec::new();

            let either_fails: bool = build_command_line_data(Args::new(below_minimum_args))
                .is_err()
                || build_command_line_data(Args::new(empty_args)).is_err();

            assert!(either_fails);
        }
    }

    mod flag_check {
        use super::*;

        #[test]
        fn rejects_invalid_flag() {
            let invalid_flag_args: Vec<&str> = vec![
                "-i",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/main.rs",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/domain.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(invalid_flag_args));

            let expected: ValidationError = ValidationError::FlagViolation;

            assert_eq!(result.unwrap_err(), expected.to_string());
        }

        #[test]
        fn accepts_valid_flag() {
            let valid_flag_args: Vec<&str> = vec![
                "-f",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/main.rs",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/domain.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(valid_flag_args));

            assert_eq!(result.is_ok(), true);
        }
    }

    mod git_init_check {
        use super::*;

        #[test]
        fn rejects_path_without_git_initialized() {
            let no_git_args: Vec<&str> = vec![
                "-f",
                "/Users/mohammadkaifyiqbal/Desktop/testCodes/test.rs",
                "./src/main.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(no_git_args));

            let expected: ValidationError = ValidationError::GitViolation(String::from(
                "/Users/mohammadkaifyiqbal/Desktop/testCodes",
            ));

            assert_eq!(result.unwrap_err(), expected.to_string());
        }

        #[test]
        fn accepts_path_with_git_initialized() {
            let git_initialized_args: Vec<&str> = vec![
                "-f",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/webflow-test/src/main.rs",
                "./src/main.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(git_initialized_args));

            assert_eq!(result.is_ok(), true);
        }
    }

    mod path_check {

        use super::*;

        #[test]
        fn rejects_nonexistent_file_paths() {
            let invalid_paths: Vec<&str> = vec![
                "-f",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/main.rs",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/alpha.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(invalid_paths));

            let expected: ValidationError = ValidationError::PathViolation(String::from(
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/alpha.rs",
            ));

            assert_eq!(result.unwrap_err(), expected.to_string());
        }

        #[test]
        fn fails_fast_on_first_validation_error() {
            let invalid_paths: Vec<&str> = vec!["-f", "./def", "./src/main.rs"];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(invalid_paths));

            let expected: ValidationError = ValidationError::PathViolation(String::from("./def"));

            assert_eq!(result.unwrap_err(), expected.to_string());
        }

        #[test]
        fn accepts_existing_absolute_paths() {
            let valid_paths: Vec<&str> = vec![
                "-f",
                "/Users/mohammadkaifyiqbal/Desktop/side-projects/commit-cli/src/main.rs",
                "./src/main.rs",
            ];

            let result: Result<CommandLineData, String> =
                build_command_line_data(Args::new(valid_paths));

            assert_eq!(result.is_ok(), true);
        }
    }
}
