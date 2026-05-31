use crate::domain::Args;

/// Strips the executable path from `args` and returns the remaining as `Args`.
pub fn parse_args(args: Vec<&str>) -> Args {
    let cli_args: Vec<&str> = args[1..].into_iter().map(|&x| x).collect();
    Args::new(cli_args)
}

// UNIT TESTS
#[cfg(test)]

mod test {
    use super::*;

    #[test]
    fn exclude_executable_arg() {
        let raw_args: Vec<&str> = vec!["target/debug/commit-cli", "file1", "file2", "--verbose"];

        assert!(
            !parse_args(raw_args)
                .0
                .contains(&"target/debug/commit-cli".to_string())
        )
    }
}
