use crate::domain::CLIArgs;

/// Exlcudes executable arg and structures the rest
///
/// # Returns
/// The `CLIArgs` containing the required usable args
pub fn parse_args(args: Vec<&str>) -> CLIArgs {
    let args: Vec<String> = args[1..]
        .to_vec()
        .into_iter()
        .map(|x: &str| x.to_string())
        .collect();

    CLIArgs(args)
}

// NOTE: UNIT TESTS
#[cfg(test)]

mod test {
    use super::*;

    #[test]
    fn exclude_executable_arg() {
        let test_args: Vec<&str> = vec!["target/debug/commit-cli", "file1", "file2", "--verbose"];

        assert!(
            !parse_args(test_args)
                .0
                .contains(&"target/debug/commit-cli".to_string())
        )
    }
}
