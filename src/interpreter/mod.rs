use crate::domain::{Cfg, DetailLevel, Prompt, Rules};

/** Interpretes the cfg and outputs a rule prompt */
pub fn build_rules(cfg: &Cfg) -> Rules {
    let mut lines: Vec<String> = Vec::new();

    // 1. COMMIT SECTION
    let commit_data = &cfg.commit;

    // 1.a: scope_required
    lines.push(if commit_data.scope_required {
        "scope required: scope is required, derive from the changed file paths".into()
    } else {
        "".into()
    });

    // 1.b: max_subject_length
    lines.push(match &commit_data.max_subject_length {
        Some(n) => format!("max subject length: subject line max {n} characters"),
        None => "".into(),
    });

    // 1.c: max_body_length
    lines.push(match &commit_data.max_body_length {
        Some(n) => format!("max body length: body max {n} characters"),
        None => "".into(),
    });

    // 1.d: include_file_names
    lines.push(if commit_data.include_file_names {
        "include file names: include the file names from the diff itself".into()
    } else {
        "".into()
    });

    // TODO: 1.e: include_author -- skipped

    // 1.f: detail_level
    lines.push(match commit_data.detail_level {
        DetailLevel::Minimal => {
            "body: 1-2 bullet points max, only if changes are non-trivial".into()
        }
        DetailLevel::Standard => {
            "body: 2-4 bullet points max, only if changes are non-trivial".into()
        }
        DetailLevel::Detailed => {
            "body: detailed explanation of what changed and why, use as many bullets as needed"
                .into()
        }
    });

    // 1.g: type_prefix
    lines.push(if commit_data.style.type_prefix {
        format!(
            "type prefix: {}",
            commit_data.style.allowed_types.join(", ")
        )
    } else {
        "".into()
    });

    // 1.h: capitalize_subject
    lines.push(if commit_data.style.capitalize_subject {
        "capitalize subject: capitalize first letter of subject line".into()
    } else {
        "capitalize subject: lowercase first letter of subject line".into()
    });

    // 1.i: use_imperative_mood
    lines.push(if commit_data.style.use_imperative_mood {
        "use imperative mood, e.g. 'add' not 'added' or 'adds'".into()
    } else {
        "".into()
    });

    Rules(
        lines
            .iter()
            .filter(|l| !l.is_empty())
            .map(|l| l.into())
            .collect::<Vec<String>>()
            .join("\n"),
    )
}

/** Interpretes the diff and rules and outputs a prompt for the Oracle Layer
to ingest */
pub fn interprete_ctx(diff_on_staged_files: String, with_rules: &String) -> Prompt {
    let prompt = format!(
        r#"
Generate a git commit message.

Rules:
{with_rules}

Diff:
{diff_on_staged_files}

Output only the commit message, no explanation."#,
    );

    Prompt(prompt)
}

// UNIT TESTS
#[cfg(test)]
mod test {
    use super::*;

    const DEFAULT_CFG: &str = include_str!("../../config.default.toml");

    // Builds a Cfg from the default config with some lines swapped out,
    // so each test only states what it changes
    fn cfg_with(replacements: &[(&str, &str)]) -> Cfg {
        let mut text = DEFAULT_CFG.to_string();
        for (from, to) in replacements {
            assert!(
                text.contains(from),
                "default config no longer contains {from:?}"
            );
            text = text.replace(from, to);
        }
        toml::from_str(&text).expect("test config should parse")
    }

    #[test]
    fn default_config_produces_every_rule_in_order() {
        let rules = build_rules(&cfg_with(&[])).0;

        assert_eq!(
            rules.lines().collect::<Vec<_>>(),
            [
                "scope required: scope is required, derive from the changed file paths",
                "max subject length: subject line max 100 characters",
                "max body length: body max 500 characters",
                "include file names: include the file names from the diff itself",
                "body: detailed explanation of what changed and why, use as many bullets as needed",
                "type prefix: feat, fix, chore, refactor, docs, test",
                "capitalize subject: lowercase first letter of subject line",
                "use imperative mood, e.g. 'add' not 'added' or 'adds'",
            ]
        );
    }

    #[test]
    fn disabled_options_drop_their_rules_without_blank_lines() {
        let rules = build_rules(&cfg_with(&[
            ("scope_required = true", "scope_required = false"),
            ("max_subject_length = 100", ""),
            ("max_body_length = 500", ""),
            ("include_file_names = true", "include_file_names = false"),
            ("type_prefix = true", "type_prefix = false"),
            ("use_imperative_mood = true", "use_imperative_mood = false"),
        ]))
        .0;

        assert_eq!(
            rules.lines().collect::<Vec<_>>(),
            [
                "body: detailed explanation of what changed and why, use as many bullets as needed",
                "capitalize subject: lowercase first letter of subject line",
            ]
        );
    }

    #[test]
    fn each_detail_level_maps_to_its_body_rule() {
        let cases = [
            (
                "minimal",
                "body: 1-2 bullet points max, only if changes are non-trivial",
            ),
            (
                "standard",
                "body: 2-4 bullet points max, only if changes are non-trivial",
            ),
            (
                "detailed",
                "body: detailed explanation of what changed and why, use as many bullets as needed",
            ),
        ];

        for (level, expected) in cases {
            let line = format!(r#"detail_level = "{level}""#);
            let rules = build_rules(&cfg_with(&[(r#"detail_level = "detailed""#, &line)])).0;

            assert!(rules.lines().any(|l| l == expected), "{level}: {rules}");
        }
    }

    #[test]
    fn capitalize_subject_switches_the_rule() {
        let rules = build_rules(&cfg_with(&[(
            "capitalize_subject = false",
            "capitalize_subject = true",
        )]))
        .0;

        assert!(
            rules
                .lines()
                .any(|l| l == "capitalize subject: capitalize first letter of subject line")
        );
    }

    #[test]
    fn prompt_places_rules_before_diff() {
        let prompt = interprete_ctx("diff --git a/x b/x".to_string(), &"rule one".to_string()).0;

        let rules_at = prompt
            .find("Rules:\nrule one")
            .expect("rules section missing");
        let diff_at = prompt
            .find("Diff:\ndiff --git a/x b/x")
            .expect("diff section missing");

        assert!(rules_at < diff_at, "rules should come before the diff");
        assert!(
            prompt
                .trim_end()
                .ends_with("Output only the commit message, no explanation.")
        );
    }
}
