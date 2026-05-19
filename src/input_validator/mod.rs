use crate::domain::CLIArgs;
use std::fs::exists;

/* Validation Grammar
*
* 1. Format: <file1> <file2> or <dir>
* 2. Length: 1 or 2
* 3. Files or dir should exists in path
* INFO: Any other args or gibberish would cause panic
*/

// NOTE: Error Messages
const LENGTH_VALD: &str = "Invalid number of arguments: expected 1 or 2, got";
const _FORMAT_VALD: &str = "Invalid argument format. Expected: <dest> <dest>";
const PATH_EXST_VALD: &str = "No such file or directory:";
const PERMISSION_DENIED: &str = "Listing permission is denied for path";

fn path_exists(path: &str) -> Result<bool, String> {
    match exists(&path) {
        Ok(res) => Ok(res),
        Err(_) => Err(format!("{PERMISSION_DENIED} :{path}")),
    }
}

pub fn validate_args(args: CLIArgs) -> Result<CLIArgs, String> {
    // validate length
    if args.0.len() < 1 || args.0.len() > 2 {
        return Err(format!(
            "[ARGLEN VIOLATION]: {LENGTH_VALD} {l}",
            l = args.0.len()
        ));
    }

    // validate if paths exists
    for path in args.0.iter() {
        match path_exists(&path) {
            Ok(n) if n == false => {
                return Err(format!("[PATH VIOLATION]:{PATH_EXST_VALD} {path}"));
            }
            Err(e) => return Err(e.to_string()),
            _ => (),
        }
    }

    Ok(args)
}

// NOTE: UNIT TESTS
#[cfg(test)]

mod test {
    use super::*;

    #[test]
    fn throws_error_on_invalid_paths() {
        let invalid_paths: Vec<&str> = vec!["./def", "./alpha.txt"];

        let result: Result<CLIArgs, String> = validate_args(CLIArgs(
            invalid_paths.iter().map(|x| x.to_string()).collect(),
        ));

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn exits_validation_on_first_err() {
        let invalid_paths: Vec<&str> = vec!["./def", "."];

        let result: Result<CLIArgs, String> = validate_args(CLIArgs(
            invalid_paths.iter().map(|x| x.to_string()).collect(),
        ));

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn throws_error_on_arg_len_violation() {
        let more_args: Vec<&str> = vec![".", ".", "."];
        let less_args: Vec<&str> = Vec::new();

        let res: bool = validate_args(arg_to_type(more_args)).is_err()
            || validate_args(arg_to_type(less_args)).is_err();

        assert!(res);
    }

    // HELPER FUNCTIONS
    #[ignore = "helper function"]
    fn arg_to_type(args: Vec<&str>) -> CLIArgs {
        CLIArgs(args.into_iter().map(|x| x.to_string()).collect())
    }
}
