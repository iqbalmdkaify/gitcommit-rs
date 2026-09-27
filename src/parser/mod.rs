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

    const DEFAULT_CFG: &str = include_str!("../../config.default.toml");

    // Writes the config to a per-test temp file so parse_config (not just
    // toml::from_str) is exercised; the file is removed before asserting
    fn parse_temp_config(test_name: &str, content: &str) -> Result<Cfg, ParserError> {
        let path = std::env::temp_dir().join(format!(
            "gitcommit-rs-{test_name}-{}.toml",
            std::process::id()
        ));
        std::fs::write(&path, content).expect("failed to write temp config");

        let result = parse_config(&path);
        let _ = std::fs::remove_file(&path);
        result
    }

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

        let data = parse_temp_config("deserialization-failure", mock_cfg_content);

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
        let bad = DEFAULT_CFG.replace(r#""detailed""#, r#""banana""#);

        let data = parse_temp_config("unknown-detail-level", &bad);

        assert!(matches!(data, Err(ParserError::CannotDeserialize(_))))
    }

    #[test]
    fn missing_optional_fields_parse_as_none() {
        let without_optionals = DEFAULT_CFG
            .replace("max_subject_length = 100", "")
            .replace("max_body_length = 500", "")
            .replace("require_confirmation = true", "");

        let cfg = parse_temp_config("missing-optionals", &without_optionals)
            .expect("optional fields should not be required");

        assert!(cfg.commit.max_subject_length.is_none());
        assert!(cfg.commit.max_body_length.is_none());
        assert!(cfg.output.require_confirmation.is_none());
    }

    #[test]
    fn missing_required_field_is_rejected() {
        let without_required = DEFAULT_CFG.replace("scope_required = true", "");

        let data = parse_temp_config("missing-required", &without_required);

        assert!(matches!(data, Err(ParserError::CannotDeserialize(_))))
    }
}
