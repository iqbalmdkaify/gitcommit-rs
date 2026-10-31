// NOTE: CfgLoader Adapter

use std::fs::read_to_string;
use toml::from_str;

use crate::domain::config::{Cfg, CfgChoice};
use crate::domain::error::AppError;
use crate::ports::config_source::CfgSource;

const DEFAULT_CFG: &str = include_str!("../../config/config.default.toml");

pub struct CfgLoader;

fn deserialize_data(content: &str) -> Result<Cfg, AppError> {
    let deserialized_data: Cfg = from_str(&content).map_err(|e| AppError::ConfigError {
        at: "config content".into(),
        reason: e.to_string(),
        vendor: "toml::de".into(),
    })?;

    Ok(deserialized_data)
}

impl CfgSource for CfgLoader {
    fn load(&self, choice: CfgChoice) -> Result<Cfg, AppError> {
        match choice {
            CfgChoice::UseDefaultCfg => {
                // the constant holds the actual content of the config file instead of
                // the path
                return deserialize_data(&DEFAULT_CFG);
            }
            CfgChoice::ChooseCfg { path } => {
                let content = read_to_string(&path).map_err(|e| AppError::ConfigError {
                    at: path.display().to_string(),
                    reason: e.to_string(),
                    vendor: "fs".into(),
                })?;

                // deserialize the data into Cfg struct
                deserialize_data(&content)
            }
        }
    }
}

// UNIT TESTS
#[cfg(test)]
mod test {
    use std::path::PathBuf;

    use super::*;

    // Writes the config to a per-test temp file so parse_config (not just
    // toml::from_str) is exercised; the file is removed before asserting
    fn parse_temp_config(test_name: &str, content: &str) -> Result<Cfg, AppError> {
        let cfg_load = CfgLoader;

        let path = std::env::temp_dir().join(format!(
            "gitcommit-rs-{test_name}-{}.toml",
            std::process::id()
        ));
        std::fs::write(&path, content).expect("failed to write temp config");

        let result = cfg_load.load(CfgChoice::ChooseCfg { path: path.clone() });
        let _ = std::fs::remove_file(&path);
        result
    }

    #[test]
    fn throw_error_on_incorrect_cfg_path() {
        let cfg_load = CfgLoader;

        let cfg_path: PathBuf = PathBuf::from("./config.toml");

        let data = cfg_load.load(CfgChoice::ChooseCfg { path: cfg_path });

        assert!(matches!(
            data,
            Err(AppError::ConfigError {
                at: _,
                reason: _,
                vendor: _
            })
        ))
    }

    #[test]
    fn throw_error_on_deserialization_failure() {
        let mock_cfg_content: &str = r#"
            title = 'TOML Example'

            [owner]
            name = 'Lisa'
        "#;

        let data = parse_temp_config("deserialization-failure", mock_cfg_content);

        assert!(matches!(
            data,
            Err(AppError::ConfigError {
                at: _,
                reason: _,
                vendor: _
            })
        ))
    }

    #[test]
    fn success_on_deserialization() {
        let cfg_load = CfgLoader;

        let data = cfg_load.load(CfgChoice::UseDefaultCfg);

        if let Err(e) = &data {
            dbg!(e);
        }

        assert!(data.is_ok())
    }

    #[test]
    fn reject_unknown_detail_level() {
        let bad = DEFAULT_CFG.replace(r#""detailed""#, r#""banana""#);

        let data = parse_temp_config("unknown-detail-level", &bad);

        assert!(matches!(
            data,
            Err(AppError::ConfigError {
                at: _,
                reason: _,
                vendor: _
            })
        ))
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

        assert!(matches!(
            data,
            Err(AppError::ConfigError {
                at: _,
                reason: _,
                vendor: _
            })
        ))
    }
}
