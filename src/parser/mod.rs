use crate::domain::Cfg;
use std::{fs::read_to_string, io, path::Path};
use thiserror::Error;
use toml::from_str;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("failed to parse config file")]
    CannotDeserialize(#[from] toml::de::Error),
    #[error("failed to read config file")]
    IoError(#[from] io::Error),
}

pub fn parse_config(cfg_file_path: &Path) -> Result<Cfg, ParserError> {
    // get the file contents as raw strings
    let content = read_to_string(cfg_file_path)?;

    // deserialize the data into Cfg struct
    let deserialized_data: Cfg = from_str(&content)?;

    Ok(deserialized_data)
}

// UNIT TESTS
#[cfg(test)]

mod test {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn throw_error_on_incorrect_cfg_path() {
        let cfg_path: PathBuf = PathBuf::from("./config.toml");

        let data = parse_config(&cfg_path);

        assert!(matches!(data, Err(ParserError::IoError(_))))
    }

    #[test]
    fn throw_error_on_deserialization_failure() {
        let mock_cfg_content: &str = r#"
            title = 'TOML Example'

            [owner]
            name = 'Lisa'
        "#;

        let data: Result<Cfg, ParserError> =
            from_str(mock_cfg_content).map_err(|e| ParserError::CannotDeserialize(e));

        assert!(matches!(data, Err(ParserError::CannotDeserialize(_))))
    }

    #[test]
    fn success_on_deserialization() {
        let default_config_path = PathBuf::from("config.default.toml");

        let data = parse_config(&default_config_path);

        if let Err(e) = &data {
            dbg!(e);
        }

        assert!(data.is_ok())
    }

    #[test]
    fn reject_unknown_detail_level() {
        let bad = include_str!("../../config.default.toml").replace(r#""detailed""#, r#""banana""#);
        assert!(from_str::<Cfg>(&bad).is_err());
    }
}
